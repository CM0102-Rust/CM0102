"""Catálogo das regras do save: cada caixa de erro do jogo alcançável a partir da carga do save.

O jogo confere o que lê do save e, quando uma conferência falha, monta a mensagem
(sprintf em 0xde1f64), o arquivo-fonte e a linha, e abre a caixa de erro 0x5e8290.
Cada caixa dessas é uma regra: o que o save precisa cumprir para o jogo aceitar.

Para cada caixa alcançável (chamadas diretas) a partir das raízes, grava uma linha com:
rotina, profundidade, arquivo-fonte, linha, mensagem, o salto que leva à caixa e a
conferência antes dele.

Uso: python regras_save.py <exe> [saida.csv] [raiz_hex ...]
     raízes padrão: load_game_data 0x82a9c0.

Limites (primeira versão): não segue chamadas indiretas (vtable, ponteiro); não cataloga
as quedas sem caixa (índice lido do save usado sem conferência, como a do injury.dat).
"""
import bisect
import collections
import csv
import os
import re
import struct
import sys

import capstone

BASE = 0x400000
CAIXA_DE_ERRO = 0x5e8290
SPLITPATH = 0x944cff      # recebe o caminho do .cpp
LINHA = 0x90d130          # recebe a linha (push imediatamente antes)
SPRINTF = 0x944c9f
RAIZES = [0x82a9c0]       # load_game_data
# leitura do save: zipdir (zopen, zread, zseek, zextract) e a CRT de arquivo (fopen, fread, fseek)
LEITORAS = {0x9326e0, 0x932c30, 0x933080, 0x933320, 0x945b00, 0x945bfe, 0x946a22}
REDE = ('network',)
INTERFACE = ('display.cpp', 'scrman.cpp', 'os.cpp')
AQUI = os.path.dirname(os.path.abspath(__file__))
MAPA = os.path.join(AQUI, '..', 'docs', 'mapa_funcoes.csv')
SALTOS_CONDICIONAIS = {'je', 'jne', 'jl', 'jle', 'jg', 'jge', 'jb', 'jbe', 'ja', 'jae',
                       'js', 'jns', 'jo', 'jno', 'jp', 'jnp', 'jcxz', 'jecxz'}


def carregar_mapa():
    funcs = []
    with open(MAPA, encoding='utf-8') as f:
        for r in csv.DictReader(f):
            funcs.append((int(r['endereco'], 16), int(r['tamanho']), r['arquivo']))
    funcs.sort()
    return funcs


def texto_em(d, va):
    off = va - BASE
    if not (0 <= off < len(d)):
        return None
    fim = d.find(b'\0', off, off + 400)
    if fim <= off:
        return None
    s = d[off:fim]
    if not all(32 <= c < 127 or c in (9, 10, 13) for c in s):
        return None
    return s.decode('latin-1')


def desmontar(md, d, ini, tam):
    return list(md.disasm(d[ini - BASE:ini - BASE + tam], ini))


def alvo_direto(ins):
    if ins.mnemonic in ('call', 'jmp') or ins.mnemonic in SALTOS_CONDICIONAIS:
        op = ins.op_str
        if op.startswith('0x'):
            try:
                return int(op, 16)
            except ValueError:
                return None
    return None


MUDAM_FLAGS = {'cmp', 'test', 'and', 'or', 'xor', 'sub', 'add', 'dec', 'inc', 'neg', 'sbb', 'adc'}


def conferencia(inss, k):
    """A instrução que decide o salto inss[k]: a última que mexe nas flags, até 4 antes."""
    for q in reversed(inss[max(0, k - 4):k]):
        if q.mnemonic in MUDAM_FLAGS:
            return '%s %s' % (q.mnemonic, q.op_str)
        if q.mnemonic in ('call', 'jmp', 'ret') or q.mnemonic in SALTOS_CONDICIONAIS:
            break
    return ''

FAMILIA = {}
for _f in ('eax ax al ah', 'ebx bx bl bh', 'ecx cx cl ch', 'edx dx dl dh',
           'esi si', 'edi di', 'ebp bp', 'esp sp'):
    for _r in _f.split():
        FAMILIA[_r] = _f.split()[0]
NOMES = {0x932c30: 'zread', 0x9326e0: 'zopen', 0x945bfe: 'fread', 0x945b00: 'fopen',
         0x946a22: 'fseek', 0x933080: 'zseek', 0x58e340: 'FILE_LLIST::add_node',
         0x58f120: 'FILE_LLIST::get_nodes', 0x58e280: 'FILE_LLIST', 0x944cf1: 'new',
         0x944e46: 'malloc', 0x945ce6: 'fwrite', 0x4c0aa0: 'file_find_first'}
GLOBAIS = {}   # endereço -> nome, do mapa da comunidade (referencias/cm0102-function-map, CC BY 4.0)
_g = os.path.join(AQUI, '..', '..', '..', '..', 'referencias', 'cm0102-function-map', 'data-map', 'globals.tsv')
for _c in (_g, os.path.join(AQUI, '..', 'referencias', 'cm0102-function-map', 'data-map', 'globals.tsv'),
           r'D:/Sistemas/CM0102/referencias/cm0102-function-map/data-map/globals.tsv'):
    if os.path.exists(_c):
        with open(_c, encoding='utf-8') as _f:
            for _r in csv.DictReader(_f, delimiter='\t'):
                try:
                    GLOBAIS[int(_r['address'], 16)] = _r['name']
                except (ValueError, KeyError):
                    pass
        break
LARGURA = {'byte': 1, 'word': 2, 'dword': 4, 'qword': 8}
DEFINEM = {'mov', 'movsx', 'movzx', 'lea', 'pop', 'xor', 'and', 'or', 'add', 'sub', 'imul', 'shl',
           'shr', 'sar', 'inc', 'dec', 'neg', 'not', 'cdq', 'sete', 'setne', 'setl', 'setg', 'sbb', 'adc'}


def indice_conferencia(inss, k):
    for f in range(k - 1, max(-1, k - 5), -1):
        q = inss[f]
        if q.mnemonic in MUDAM_FLAGS:
            return f
        if q.mnemonic in ('call', 'jmp', 'ret') or q.mnemonic in SALTOS_CONDICIONAIS:
            break
    return None


def operandos(ins):
    return [o.strip() for o in ins.op_str.split(',')] if ins.op_str else []


def nome_chamada(a):
    return NOMES.get(a, '%#x' % a) if a is not None else '?'


def args_da_chamada(inss, c, n=4):
    """Os n primeiros argumentos empurrados antes de inss[c] (do último push para trás)."""
    args = []
    for q in reversed(inss[max(0, c - 12):c]):
        if q.mnemonic == 'push':
            args.append(q.op_str)
            if len(args) == n:
                break
        elif q.mnemonic in ('call', 'ret', 'jmp'):
            break
    return args


def descrever_memoria(inss, i, op, prof):
    m = re.match(r'(byte|word|dword|qword) ptr \[(.+)\]', op)
    if not m:
        return op
    larg, dentro = m.group(1), m.group(2)
    if re.fullmatch(r'0x[0-9a-f]+', dentro):
        nome = GLOBAIS.get(int(dentro, 16))
        return '%s [%s]%s' % (larg, dentro, (' ' + nome) if nome else '')
    m2 = re.match(r'(e[a-z]{2})(?: \+ ([a-z]{3}(?:\*\d)?))?(?: ([+-]) (0x[0-9a-f]+|\d+))?$', dentro)
    if not m2:
        return '%s [%s]' % (larg, dentro)
    base, idx, sinal, desl = m2.groups()
    off = ('%s%s' % (sinal, desl)) if desl else '+0'
    if base == 'esp':
        return '%s %s da pilha (local ou argumento)' % (larg, off)
    if prof >= 2:
        return '%s %s de %s' % (larg, off, base)
    b = origem_registro(inss, i, base, prof + 1)
    extra = (' índice %s' % idx) if idx else ''
    return '%s %s%s de [%s]' % (larg, off, extra, b)


def origem_registro(inss, i, reg, prof=0):
    """De onde vem o valor de reg antes de inss[i]: anda para trás até 30 instruções."""
    fam = FAMILIA.get(reg)
    if fam is None:
        return reg
    for j in range(i - 1, max(-1, i - 31), -1):
        q = inss[j]
        if q.mnemonic in ('ret', 'jmp'):
            break
        if q.mnemonic == 'call':
            if fam == 'eax':
                a = alvo_direto(q)
                desc = 'retorno de %s' % nome_chamada(a)
                if a in (0x932c30, 0x945bfe):
                    args = args_da_chamada(inss, j)
                    if len(args) >= 3:
                        desc += '(tamanho %s, quantidade %s)' % (args[1], args[2])
                return desc
            if fam in ('ecx', 'edx'):
                return 'perdido na chamada %s' % nome_chamada(alvo_direto(q))
            continue
        ops = operandos(q)
        if not ops or FAMILIA.get(ops[0]) != fam or q.mnemonic not in DEFINEM:
            continue
        if q.mnemonic == 'xor' and len(ops) == 2 and ops[0] == ops[1]:
            return '0'
        if q.mnemonic in ('mov', 'movsx', 'movzx', 'lea') and len(ops) == 2:
            src = ops[1]
            if 'ptr' in src or src.startswith('['):
                if q.mnemonic == 'lea':
                    return 'endereço ' + src
                return descrever_memoria(inss, j, src, prof)
            if src.startswith('0x') or src.isdigit():
                return 'constante %s' % src
            if prof < 3:
                return origem_registro(inss, j, src, prof + 1)
            return src
        if q.mnemonic == 'pop':
            return 'pop'
        # aritmética sobre o próprio registro: segue a origem e anota a conta
        if prof < 3:
            return '%s (depois de %s %s)' % (origem_registro(inss, j, ops[0], prof + 1), q.mnemonic, q.op_str)
        return '%s %s' % (q.mnemonic, q.op_str)
    return '%s na entrada do bloco' % reg


def origem_do_salto(inss, k):
    f = indice_conferencia(inss, k)
    if f is None:
        return ''
    ops = operandos(inss[f])
    if not ops:
        return ''
    def um(op):
        if 'ptr' in op:
            return descrever_memoria(inss, f, op, 0)
        if op.startswith('0x') or op.isdigit():
            return op
        return origem_registro(inss, f, op)
    o = um(ops[0])
    if inss[f].mnemonic == 'cmp' and len(ops) == 2 and not (ops[1].startswith('0x') or ops[1].isdigit()):
        o += ' VS ' + um(ops[1])
    elif inss[f].mnemonic == 'cmp' and len(ops) == 2:
        o += ' VS ' + ops[1]
    return o


def tipo_da_regra(msg, saltos, origem=''):
    """Classificação grosseira, para a triagem; a palavra final é de quem lê a rotina."""
    m = msg.lower()
    if '0xdd7110' in origem:
        return 'versao'    # g_game_data_version: o que muda conforme a versão de quem gravou o save
    if 'alloc' in m or 'memory' in m:
        return 'memoria'
    if any(w in m for w in ('read', 'open', 'seek', 'write', 'find', 'extract', 'load', 'insert cd')):
        return 'arquivo'
    if any(c.endswith('(cmp eax, 1)') for c in saltos):
        return 'arquivo'   # zread/fread devolve o número de itens lidos
    for c in saltos:
        m2 = re.search(r'cmp [^,]+, (0x[0-9a-f]+|\d+)\)', c)
        if m2 and int(m2.group(1), 0) >= 0x3e000:
            return 'versao'
    for c in saltos:
        if 'cmp' in c and ', 0x' in c and not c.rstrip(')').endswith(', 1'):
            return 'faixa'
    return 'conferencia'


def regras_da_rotina(d, inss, arquivo_fn):
    """As caixas de erro de uma rotina já desmontada."""
    regras = []
    for i, ins in enumerate(inss):
        if ins.mnemonic != 'call' or alvo_direto(ins) != CAIXA_DE_ERRO:
            continue
        # o bloco da caixa: volta até depois de um ret/jmp ou de outra caixa
        j = i - 1
        pulo = None   # salto condicional que passa por cima da caixa (a caixa abre quando ele NÃO salta)
        while j >= 0:
            pj = inss[j]
            if pj.mnemonic in ('ret', 'jmp') or (pj.mnemonic == 'call' and alvo_direto(pj) == CAIXA_DE_ERRO):
                break
            if pj.mnemonic in SALTOS_CONDICIONAIS and (alvo_direto(pj) or 0) > ins.address:
                pulo = j
                break
            j -= 1
        bloco = inss[j + 1:i + 1]
        ini_bloco = bloco[0].address
        msg, fonte, linha = '', '', ''
        for k, b in enumerate(bloco):
            if b.mnemonic == 'push' and b.op_str.startswith('0x'):
                s = texto_em(d, int(b.op_str, 16))
                if s is None:
                    continue
                if s.lower().endswith('.cpp') or s.lower().endswith('.h'):
                    fonte = s.replace('\\', '/').split('/code/')[-1]
                elif s not in ('v%s %s.%s %d', 'Error') and not msg:
                    msg = s
            if b.mnemonic == 'call' and alvo_direto(b) == LINHA and k >= 1:
                for p in reversed(bloco[max(0, k - 4):k]):
                    if p.mnemonic == 'push' and p.op_str.startswith('0x'):
                        linha = str(int(p.op_str, 16))
                        break
        if not fonte:
            fonte = arquivo_fn.split('/code/')[-1]
        # quem salta para dentro do bloco, e a conferência antes do salto
        saltos, msgs, origens = [], [], []
        for k, s in enumerate(inss):
            a = alvo_direto(s)
            if a is not None and s.mnemonic != 'call' and ini_bloco <= a <= ins.address:
                antes = inss[k - 1] if k else None
                conf = conferencia(inss, k) if s.mnemonic != 'jmp' else ''
                if antes is not None and antes.mnemonic == 'push' and antes.op_str.startswith('0x'):
                    t = texto_em(d, int(antes.op_str, 16))
                    if t and t not in msgs:
                        msgs.append(t)
                if s.mnemonic != 'jmp':
                    o = origem_do_salto(inss, k)
                    if o and o not in origens:
                        origens.append(o)
                    saltos.append('salta se %#x %s (%s)' % (s.address, s.mnemonic, conf))
        if pulo is not None:
            p = inss[pulo]
            o = origem_do_salto(inss, pulo)
            if o and o not in origens:
                origens.insert(0, o)
            saltos.insert(0, 'abre se %#x %s NAO saltar (%s)' % (p.address, p.mnemonic, conferencia(inss, pulo)))
        if msgs and not msg:
            msg = ' / '.join(msgs)
        regras.append(dict(caixa='%#x' % ins.address, fonte=fonte, linha=linha,
                           mensagem=msg, tipo=tipo_da_regra(msg, saltos, ' '.join(origens)),
                           origem=' | '.join(origens[:4]), saltos=' | '.join(saltos[:6])))
    return regras


SALTOS_DE_LIMITE = {'jge', 'jae', 'jg', 'ja', 'jl', 'jb', 'jle', 'jbe'}


def indices_sem_limite(inss):
    """Regras implícitas: campo lido da memória e usado como índice (multiplicado e somado a uma base,
    ou como índice de [base + r*k]) sem comparação com um limite superior no caminho."""
    achados = []
    for i, ins in enumerate(inss):
        if ins.mnemonic not in ('mov', 'movsx', 'movzx'):
            continue
        ops = operandos(ins)
        if len(ops) != 2 or 'ptr' not in ops[1] or FAMILIA.get(ops[0]) is None or 'esp' in ops[1]:
            continue
        if re.search(r'\[0x[0-9a-f]+\]', ops[1]):
            continue  # global (contagem, ponteiro de tabela), não campo
        reg = FAMILIA[ops[0]]
        vivos = {reg}
        conta, limitado, uso = [], False, None
        for j in range(i + 1, min(len(inss), i + 14)):
            q = inss[j]
            if q.mnemonic in ('ret', 'jmp', 'call'):
                break
            qo = operandos(q)
            if q.mnemonic in ('cmp', 'test') and qo and FAMILIA.get(qo[0]) in vivos:
                outro = qo[1] if len(qo) > 1 else ''
                nxt = inss[j + 1].mnemonic if j + 1 < len(inss) else ''
                if q.mnemonic == 'cmp' and outro not in ('-1', '0', '0xffffffff') and nxt in SALTOS_DE_LIMITE:
                    limitado = True
                    break
                continue
            m = re.search(r'\[(e[a-z]{2}) \+ (e[a-z]{2})\*(\d)', q.op_str)
            if m and FAMILIA.get(m.group(2)) in vivos and 'lea' != q.mnemonic and conta == []:
                uso = q
                break
            if q.mnemonic == 'lea' and len(qo) == 2:
                m2 = re.match(r'(?:\w+ ptr )?\[(e[a-z]{2}) \+ (e[a-z]{2})\*(\d)\]', qo[1])
                if m2 and FAMILIA.get(m2.group(1)) in vivos and m2.group(1) == m2.group(2):
                    conta.append('%s %s' % (q.mnemonic, q.op_str))
                    vivos.add(FAMILIA.get(qo[0]))
                    continue
            if q.mnemonic in ('shl', 'imul') and qo and FAMILIA.get(qo[0]) in vivos | {None} and (
                    q.mnemonic == 'shl' or any(FAMILIA.get(x) in vivos for x in qo[1:])):
                conta.append('%s %s' % (q.mnemonic, q.op_str))
                if qo and FAMILIA.get(qo[0]):
                    vivos.add(FAMILIA.get(qo[0]))
                continue
            if conta and q.mnemonic == 'add' and qo and FAMILIA.get(qo[0]) in vivos:
                # índice escalado somado a uma base: o próximo acesso por esse registro é o uso
                for k in range(j + 1, min(len(inss), j + 4)):
                    if FAMILIA.get(qo[0]) and ('[%s' % qo[0]) in inss[k].op_str:
                        uso = inss[k]
                        break
                break
            if qo and FAMILIA.get(qo[0]) in vivos and q.mnemonic in DEFINEM and not conta:
                vivos.discard(FAMILIA.get(qo[0]))
                if not vivos:
                    break
        if uso is not None and not limitado:
            achados.append(dict(leitura='%#x' % ins.address, campo=ops[1], conta=' ; '.join(conta),
                                uso='%#x %s %s' % (uso.address, uso.mnemonic, uso.op_str)))
    return achados


def classe_e_reparo(r):
    """O tipo de regra para o corretor e o reparo genérico, com o risco."""
    o, g, t = r['origem'], r['grupo'], r['tipo']
    if g in ('rede', 'memoria', 'interface'):
        return 'fora', ''
    if t == 'versao':
        return 'versao', 'nenhum: o save é de outra versão do jogo'
    if re.search(r'retorno de (zread|fread|fseek|zseek|fopen|zopen|FILE_LLIST|file_find_first|0x945ce6|fwrite)', o):
        return 'estrutura', 'item ausente ou curto: refazer o item vazio (com perda) ou recuperar de outro save'
    if re.search(r'g_[a-z_]*(count|num|total)', o) or re.search(r'VS .*\[0x[0-9a-f]+\] g_\w*(count|num)', o):
        return 'referencia', 'índice fora da tabela: trocar por -1 / nenhum (seguro se o campo aceita nenhum)'
    faixa = ('faixa', 'valor fora da faixa: trazer para o limite ou para o padrão (seguro)')
    if t == 'faixa':
        return faixa
    if re.search(r'retorno de (malloc|new)', o):
        return 'fora', ''
    for parte in o.split(' | '):
        if ' VS ' not in parte:
            continue
        esq, dir_ = parte.split(' VS ', 1)
        if re.fullmatch(r'-?(0x[0-9a-f]+|\d+)', dir_.strip()):
            if int(dir_.strip(), 0) not in (0, -1, 1, 0xffffffff):
                return faixa
            continue
        lados = (esq, dir_)
        if all(('de [' in x or re.search(r'\[0x[0-9a-f]+\]', x)) and 'entrada do bloco' not in x.split(' (')[0]
               and 'retorno de' not in x for x in lados):
            return 'consistencia', 'dois valores do save que precisam bater: refazer o derivado a partir do outro'
    partes = [x.split(' VS ')[0] for x in o.split(' | ') if x]
    if partes and all(('da pilha' in x or 'entrada do bloco' in x or x in ('0', 'pop')) and ' de [' not in x
                      for x in partes):
        return 'assercao', 'argumento ou local da rotina: o defeito está em quem chamou, ler a rotina'
    return 'estado', 'campo nulo ou estado de um registro: ler a rotina'


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    exe = sys.argv[1]
    saida = sys.argv[2] if len(sys.argv) > 2 else os.path.join(AQUI, '..', 'docs', 'regras_save.csv')
    raizes = [int(x, 16) for x in sys.argv[3:]] or RAIZES
    d = open(exe, 'rb').read()
    funcs = carregar_mapa()
    inicios = [f[0] for f in funcs]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def rotina_de(va):
        i = bisect.bisect_right(inicios, va) - 1
        return funcs[i] if i >= 0 and va < funcs[i][0] + funcs[i][1] else None

    prof = {}
    fila = collections.deque()
    for r in raizes:
        f = rotina_de(r)
        if f:
            prof[f[0]] = 0
            fila.append(f)
    linhas, implicitas = [], []
    le = set()                                # rotinas que leem do save ou de arquivo
    itens = collections.defaultdict(set)      # arquivo-fonte -> itens do save citados
    while fila:
        ini, tam, arq = fila.popleft()
        inss = desmontar(md, d, ini, tam)
        regras = regras_da_rotina(d, inss, arq)
        for a_ in indices_sem_limite(inss):
            implicitas.append(dict(fonte=arq.split('/code/')[-1], rotina='%#x' % ini, profundidade=prof[ini], **a_))
        for regra in regras:
            linhas.append(dict(rotina='%#x' % ini, profundidade=prof[ini], **regra))
        fontes = {r['fonte'] for r in regras} | ({arq.split('/code/')[-1]} if arq else set())
        for ins in inss:
            if ins.mnemonic == 'push' and ins.op_str.startswith('0x'):
                t = texto_em(d, int(ins.op_str, 16))
                if t and len(t) < 60 and t.lower().endswith(('.dat', '.tmp')):
                    for f in fontes:
                        itens[f].add(t)
            if ins.mnemonic == 'call':
                a = alvo_direto(ins)
                if a in LEITORAS:
                    le.add(ini)
                if a is None or a in (CAIXA_DE_ERRO, SPLITPATH, LINHA, SPRINTF):
                    continue
                g = rotina_de(a)
                if g and g[0] not in prof:
                    prof[g[0]] = prof[ini] + 1
                    fila.append(g)
    # os erros do file_llist.CPP também são leitura (listas encadeadas dos .tmp)
    le |= {int(r['rotina'], 16) for r in linhas if r['fonte'].lower() == 'file_llist.cpp'}
    for r in linhas:
        f = r['fonte'].lower()
        if any(x in f for x in REDE):
            r['grupo'] = 'rede'
        elif r['tipo'] == 'memoria':
            r['grupo'] = 'memoria'
        elif f in INTERFACE:
            r['grupo'] = 'interface'
        elif int(r['rotina'], 16) in le:
            r['grupo'] = 'leitura'      # a rotina lê do save: a regra confere o que acabou de ler
        else:
            r['grupo'] = 'uso'          # conferência no uso; pode ser dado do save, pedir a leitura da rotina
        r['itens'] = '; '.join(sorted(itens.get(r['fonte'], ())))
        r['classe'], r['reparo'] = classe_e_reparo(r)
    linhas.sort(key=lambda r: (r['fonte'], int(r['linha'] or 0), r['caixa']))
    with open(saida, 'w', newline='', encoding='utf-8') as f:
        w = csv.DictWriter(f, fieldnames=['fonte', 'linha', 'grupo', 'tipo', 'itens', 'classe', 'reparo', 'mensagem', 'origem', 'rotina', 'profundidade',
                                          'caixa', 'saltos'])
        w.writeheader()
        w.writerows(linhas)
    saida_imp = os.path.join(os.path.dirname(saida), 'regras_implicitas.csv')
    implicitas.sort(key=lambda r: (r['fonte'], r['rotina'], r['leitura']))
    with open(saida_imp, 'w', newline='', encoding='utf-8') as f:
        w = csv.DictWriter(f, fieldnames=['fonte', 'rotina', 'profundidade', 'leitura', 'campo', 'conta', 'uso'])
        w.writeheader()
        w.writerows(implicitas)
    print('regras implícitas (índice sem limite): %d em %d rotinas -> %s' % (
        len(implicitas), len({r['rotina'] for r in implicitas}), os.path.normpath(saida_imp)))
    por_fonte = collections.Counter(r['fonte'] for r in linhas)
    print('por grupo:', dict(collections.Counter(r['grupo'] for r in linhas)))
    print('por classe:', dict(collections.Counter(r['classe'] for r in linhas if r['grupo'] in ('leitura', 'uso'))))
    print('por tipo:', dict(collections.Counter(r['tipo'] for r in linhas)))
    print('rotinas alcançadas: %d; caixas de erro: %d; arquivos-fonte: %d'
          % (len(prof), len(linhas), len(por_fonte)))
    for fonte, n in por_fonte.most_common(40):
        print('  %4d  %s' % (n, fonte))
    print('->', os.path.normpath(saida))


if __name__ == '__main__':
    main()
