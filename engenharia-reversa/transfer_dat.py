r"""Lê o transfer.dat de um save campo a campo, na ordem de TRANSFER_MANAGER::load_from_disk (0x8bc020), com
as ofertas (TRANSFER_OFFER::load, 0x8e5790) e as listas de observação (Shortlist_Manager::load, 0x83a9d0) no meio.
O leiaute vem do porte em Rust (rust/src/motor/transfer_manager.rs, transfer_offer.rs, shortlist_manager.rs).
Prova: o leitor consome o item exatamente até o último byte (versão de dados >= 0x3e017, a do 3.9.68).

Uso: python transfer_dat.py SAVE.sav [SAVE2.sav ...]      resumo de cada save e a conferência do tamanho
"""
import struct
import sys

sys.path.insert(0, __import__('os').path.dirname(__file__))
import prova_save as ps  # noqa: E402

OFERTA = 0x41      # +8 clube comprador, +0xc pessoa alvo, +0x20 vaga no vetor, +0x28 vaga na negociação (-1)
CLUBE_OBS = 9      # entrada de clube das listas de observação: +0 ponteiro (0 = sem lista), +5 reputação
VAGA_OBS = 0x25    # 40 vagas por clube


class Leitor:
    def __init__(self, b):
        self.b, self.p = b, 0

    def pega(self, n):
        if self.p + n > len(self.b):
            raise ValueError('acabou em %d (pedido %d, item %d)' % (self.p, n, len(self.b)))
        x = self.b[self.p:self.p + n]
        self.p += n
        return x

    def i32(self):
        return struct.unpack('<i', self.pega(4))[0]

    def u16(self):
        return struct.unpack('<H', self.pega(2))[0]


def ofertas(r):
    cap, n = r.i32(), r.i32()
    lista = []
    for _ in range(n):
        o = r.p
        rec = r.pega(OFERTA)
        rivais = [r.i32() for _ in range(r.u16())]
        trocas = [r.pega(7) for _ in range(r.u16())]
        clube, pessoa = struct.unpack_from('<ii', rec, 8)
        vaga, _serial, negoc = struct.unpack_from('<iii', rec, 0x20)
        lista.append(dict(pos=o, clube=clube, pessoa=pessoa, vaga=vaga, negociacao=negoc, rivais=rivais, trocas=len(trocas)))
    return cap, lista


def ler(b, n_staff, n_clubes):
    """Devolve as seções com a posição de cada uma no item; levanta ValueError se o leiaute não fecha."""
    r = Leitor(b)
    s = {}
    s['ofertas'] = ofertas(r)
    s['negociacoes'] = ofertas(r)
    s['agenda'] = r.p
    for _ in range(150):
        r.pega(4 * r.u16())
    s['dia'] = r.p
    r.pega(1 + 8 + 1)
    s['observacao'] = r.p
    pares = r.i32()
    r.pega(8 * pares)
    contagens = [r.i32() for _ in range(16)]
    r.i32()  # capacidade das listas por posição
    for _grupo in range(2):
        for c in contagens:
            r.pega(12 * c)
    entradas = r.pega(CLUBE_OBS * n_clubes)
    for k in range(n_clubes):
        if struct.unpack_from('<I', entradas, k * CLUBE_OBS)[0]:
            r.pega(40 * VAGA_OBS)
    s['serial'] = r.i32()
    s['passadas'] = (r.p, r.i32())
    r.pega(0x25 * s['passadas'][1])
    s['futuras'] = (r.p, r.i32())
    r.pega(12 * s['futuras'][1])
    s['pessoas'] = r.p
    r.pega(8 * n_staff)
    s['parcelas'] = (r.p, r.u16())
    r.pega(13 * s['parcelas'][1])
    for nome in ('percentual_venda', 'bonus_jogos', 'bonus_selecao'):
        s[nome] = (r.p, r.i32())
        r.pega(13 * s[nome][1])
    s['emprestimos_clube'] = r.p
    r.pega(16 * n_clubes)
    s['livres'] = (r.p, r.u16())
    r.pega(9 * s['livres'][1])
    s['permissoes'] = (r.p, r.i32())
    r.pega(14 * s['permissoes'][1])
    s['emprestimos_negociados'] = (r.p, r.u16())
    r.pega(0x50 * s['emprestimos_negociados'][1])
    s['fim'] = r.p
    if r.p != len(b):
        raise ValueError('sobraram %d bytes' % (len(b) - r.p))
    return s


def do_save(caminho):
    d = open(caminho, 'rb').read()
    t, _, it = ps.indice(d)
    pos = {n: (p, sz) for n, p, sz in it}
    item = lambda n: ps.conteudo(d, t, *pos[n])  # noqa: E731
    ns = len(item('staff.dat')) // 110
    nc = len(item('club.dat')) // 581 + len(item('nat_club.dat')) // 581  # g_club_count: clubes e seleções
    b = item('transfer.dat')
    return ler(b, ns, nc), ns, nc, len(b)


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    for c in sys.argv[1:]:
        s, ns, nc, tam = do_save(c)
        cap, ofs = s['ofertas']
        capn, negs = s['negociacoes']
        print('%s: %d bytes, pessoas %d, clubes %d; ofertas %d (vetor %d), negociações %d (vetor %d), passadas %d, '
              'futuras %d, livres %d, permissões %d, empréstimos negociados %d; fecha no último byte'
              % (c, tam, ns, nc, len(ofs), cap, len(negs), capn, s['passadas'][1], s['futuras'][1], s['livres'][1],
                 s['permissoes'][1], s['emprestimos_negociados'][1]))


if __name__ == '__main__':
    main()
