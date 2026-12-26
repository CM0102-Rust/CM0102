r"""Builds the standalone exe (docs/EXE_INDEPENDENTE.md): cargo build in exe/, then adds the section `.orig` over the
original image's range and writes exe/target/i686-pc-windows-msvc/release/cm0102-rust.exe.

Why: in a 32-bit process Windows maps its own files, stacks and heaps at 0x400000..0xe30000 before any code of ours
runs; only the exe's image comes first. exe/build.rs links at 0x400000 with /ALIGN:0x1000000, so the linker's first
section starts at 0x1400000 and 0x401000..0x1400000 is a gap of our own image. Here a section header is added for
0x401000 up to the first section (uninitialized: no bytes in the file; read, write, execute), in front of the others,
which do not move: no relocation, no address changes. Windows wants the sections contiguous at the section alignment,
so the alignment goes back to the page and each section's virtual size grows up to the next one (zero pages). The
loader then commits that range for us, zeroed, and src/main.rs fills it.

`--x64` builds the 64-bit exe instead: the source of x64_tree.py, in x64/exe/target/x86_64-pc-windows-msvc/release
(the same section; only the PE header's fields sit elsewhere).

Usage: python montar_exe.py [--sem-compilar] [--x64]
"""
import os
import struct
import subprocess
import sys

R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
X64 = '--x64' in sys.argv
EXE_DIR = os.path.join(R, *(['x64'] if X64 else []), 'exe')
SAIDA = os.path.join(EXE_DIR, 'target', 'x86_64-pc-windows-msvc' if X64 else 'i686-pc-windows-msvc', 'release')
INICIO, FIM = 0x401000, 0xde7000  # the original's .text .. end of its image (exe/src/data/mod.rs IMAGE_END)
RSRC, RSRC_TAM = 0xde5000, 0x1238  # the original's .rsrc (exe/src/data/mod.rs RESOURCE_DIRECTORY)
CARACTERISTICAS = 0x00000080 | 0x20000000 | 0x40000000 | 0x80000000  # uninitialized data, execute, read, write


def secao_orig(b):
    """The exe's bytes with `.orig` as the first section; refuses anything unexpected."""
    b = bytearray(b)
    pe = struct.unpack_from('<I', b, 0x3c)[0]
    n = struct.unpack_from('<H', b, pe + 6)[0]
    opt = pe + 0x18
    tam_opt = struct.unpack_from('<H', b, pe + 0x14)[0]
    base = struct.unpack_from('<Q', b, opt + 0x18)[0] if X64 else struct.unpack_from('<I', b, opt + 0x1c)[0]
    if struct.unpack_from('<H', b, opt)[0] != (0x20b if X64 else 0x10b) or base != 0x400000:
        sys.exit('not the expected PE at 0x400000 (exe/build.rs links at /BASE:0x400000)')
    tabela = opt + tam_opt
    nomes = [bytes(b[tabela + 40 * k:tabela + 40 * k + 8]).rstrip(b'\0') for k in range(n)]
    if b'.orig' in nomes:
        sys.exit('.orig is already there')
    primeira = struct.unpack_from('<I', b, tabela + 12)[0]
    if primeira < FIM - 0x400000:
        sys.exit('the first section is at RVA %#x, inside the original range (exe/build.rs needs /ALIGN:0x1000000)' % primeira)
    tam_cab = struct.unpack_from('<I', b, opt + 0x3c)[0]
    fim_tabela = tabela + 40 * (n + 1)
    if fim_tabela > tam_cab or any(b[tabela + 40 * n:fim_tabela]):
        sys.exit('no room in the PE header for one more section')
    # Windows wants the sections contiguous at SectionAlignment: the alignment goes back to the page, .orig runs from
    # 0x1000 up to the first section, and each section's virtual size grows up to the next one (zero pages, nothing moves)
    b[tabela + 40:fim_tabela] = b[tabela:tabela + 40 * n]
    cab = struct.pack('<8sIIIIIIHHI', b'.orig', primeira - (INICIO - 0x400000), INICIO - 0x400000, 0, 0, 0, 0, 0, 0, CARACTERISTICAS)
    b[tabela:tabela + 40] = cab
    n += 1
    struct.pack_into('<H', b, pe + 6, n)
    vas = [struct.unpack_from('<I', b, tabela + 40 * k + 12)[0] for k in range(n)]
    for k in range(1, n - 1):
        struct.pack_into('<I', b, tabela + 40 * k + 8, vas[k + 1] - vas[k])
    struct.pack_into('<I', b, opt + 0x20, 0x1000)  # SectionAlignment
    ultima = tabela + 40 * (n - 1)
    fim = struct.unpack_from('<I', b, ultima + 12)[0] + struct.unpack_from('<I', b, ultima + 8)[0]
    struct.pack_into('<I', b, opt + 0x38, (fim + 0xfff) & ~0xfff)  # SizeOfImage
    nao_inic = struct.unpack_from('<I', b, opt + 0x0c)[0]
    struct.pack_into('<I', b, opt + 0x0c, nao_inic + primeira - (INICIO - 0x400000))
    # the resources: the original's .rsrc, which src/main.rs copies to 0xde5000 at start-up (exe/src/data/rsrc.rs), is
    # what LoadIcon/LoadCursor read through this directory entry; at load time the range is still zero (an empty
    # directory, so no manifest is looked for)
    recursos = opt + (0x80 if X64 else 0x70)
    if struct.unpack_from('<II', b, recursos) != (0, 0):
        sys.exit('the linked exe has resources of its own; the original\'s would replace them')
    struct.pack_into('<II', b, recursos, RSRC - 0x400000, RSRC_TAM)
    # the original's operating system and subsystem version, 4.0 (the linker takes nothing below 5.01 for x86): from 6.0
    # on, Windows reports the window frame without its padded border, and the game, which sizes its window from
    # GetSystemMetrics, came out 10 pixels smaller than the original's (client 790 x 590 instead of 800 x 600)
    for at in (0x28, 0x30):  # MajorOperatingSystemVersion/Minor, MajorSubsystemVersion/Minor
        struct.pack_into('<HH', b, opt + at, 4, 0)
    struct.pack_into('<I', b, opt + 0x40, 0)  # checksum: not checked for an exe; stale after the change
    return bytes(b)


def main():
    if X64:
        subprocess.run([sys.executable, os.path.join(R, 'engenharia-reversa', 'x64_tree.py')], check=True)
    if '--sem-compilar' not in sys.argv:
        subprocess.run(['cargo', 'build', '--release'], cwd=EXE_DIR, check=True)
    origem = os.path.join(SAIDA, 'cm0102.exe')
    destino = os.path.join(SAIDA, 'cm0102-rust.exe')
    open(destino, 'wb').write(secao_orig(open(origem, 'rb').read()))
    print('written', destino)


if __name__ == '__main__':
    main()
