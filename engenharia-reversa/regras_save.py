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


def tipo_da_regra(msg, saltos):
    """Classificação grosseira, para a triagem; a palavra final é de quem lê a rotina."""
    m = msg.lower()
    if 'alloc' in m or 'memory' in m:
        return 'memoria'
    if any(w in m for w in ('read', 'open', 'seek', 'write', 'find', 'extract', 'load', 'insert cd')):
        return 'arquivo'
    if any(c.endswith('(cmp eax, 1)') for c in saltos):
        return 'arquivo'   # zread/fread devolve o número de itens lidos
    for c in saltos:
        m2 = re.search(r'cmp [^,]+, (0x[0-9a-f]+|\d+)\)', c)
        if m2 and int(m2.group(1), 0) >= 0x3e000:
            return 'texto'   # id de texto do language.ldb, não limite de campo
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
        saltos, msgs = [], []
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
                    saltos.append('salta se %#x %s (%s)' % (s.address, s.mnemonic, conf))
        if pulo is not None:
            p = inss[pulo]
            saltos.insert(0, 'abre se %#x %s NAO saltar (%s)' % (p.address, p.mnemonic, conferencia(inss, pulo)))
        if msgs and not msg:
            msg = ' / '.join(msgs)
        regras.append(dict(caixa='%#x' % ins.address, fonte=fonte, linha=linha,
                           mensagem=msg, tipo=tipo_da_regra(msg, saltos), saltos=' | '.join(saltos[:6])))
    return regras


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
    linhas = []
    le = set()                                # rotinas que leem do save ou de arquivo
    itens = collections.defaultdict(set)      # arquivo-fonte -> itens do save citados
    while fila:
        ini, tam, arq = fila.popleft()
        inss = desmontar(md, d, ini, tam)
        regras = regras_da_rotina(d, inss, arq)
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
    linhas.sort(key=lambda r: (r['fonte'], int(r['linha'] or 0), r['caixa']))
    with open(saida, 'w', newline='', encoding='utf-8') as f:
        w = csv.DictWriter(f, fieldnames=['fonte', 'linha', 'grupo', 'tipo', 'itens', 'mensagem', 'rotina', 'profundidade',
                                          'caixa', 'saltos'])
        w.writeheader()
        w.writerows(linhas)
    por_fonte = collections.Counter(r['fonte'] for r in linhas)
    print('por grupo:', dict(collections.Counter(r['grupo'] for r in linhas)))
    print('por tipo:', dict(collections.Counter(r['tipo'] for r in linhas)))
    print('rotinas alcançadas: %d; caixas de erro: %d; arquivos-fonte: %d'
          % (len(prof), len(linhas), len(por_fonte)))
    for fonte, n in por_fonte.most_common(40):
        print('  %4d  %s' % (n, fonte))
    print('->', os.path.normpath(saida))


if __name__ == '__main__':
    main()
