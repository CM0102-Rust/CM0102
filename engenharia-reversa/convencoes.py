"""Checks the calling convention of every routine of ours that takes the place of one of the original's: the bytes it takes
off the stack when it returns, by its ABI and its arguments (`extern "thiscall" fn(usize, u32)` takes 4), against the `ret N`
of the original's machine code. When they differ the caller's stack is left wrong, and nothing else shows it: the
comparers call both sides with the same wrong type.

`conferir_assinaturas.py` does it for the functions of the exe that our code calls; this one, for ours. It was missing
until 23/12/2026: 0x4a2810, 0x4a2b10 and 0x4a5010 (`ret 0xc`) were ported as `extern "C"`, and the Team Stats and Player
Stats tabs closed the game from v1.0 to v2.0.3.

Usage: python convencoes.py [--exe EXE] (default jogo\\cm0102.exe). About a minute. Prints the wrong ones; exit code 1 when
there is one (publicar_leva.py stops on it).
"""
import collections
import glob
import os
import re
import sys

import capstone
import pefile

R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = sys.argv[sys.argv.index('--exe') + 1] if '--exe' in sys.argv else os.path.join(R, 'jogo', 'cm0102.exe')
TWO_WORDS = ('f64', 'u64', 'i64', 'GameDate')  # the arguments that take 8 bytes; every other one takes 4
NEVER_RETURN = (0x945934,)  # exit
FIRST, LAST = 0x401000, 0x960000

pe = pefile.PE(EXE, fast_load=True)
BASE, IMAGE = pe.OPTIONAL_HEADER.ImageBase, pe.get_memory_mapped_image()
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def arguments(text):
    """The types of a list of arguments, with the commas inside other types left alone."""
    out, depth, start = [], 0, 0
    for k, c in enumerate(text + ','):
        depth += (c in '([<') - (c in ')]>')
        if c == ',' and depth == 0:
            out.append(text[start:k])
            start = k + 1
    return [a.split(':', 1)[1].strip() for a in out if ':' in a]


def taken_by_ours(abi, types):
    size = sum(8 if t in TWO_WORDS else 4 for t in types)
    return {'C': 0, 'stdcall': size, 'system': size, 'thiscall': size - 4, 'fastcall': max(0, size - 8)}[abi]


def taken_by_the_original(start):
    """How many times each `ret N` ends the routine at `start`, following its jumps and its tables of jumps."""
    seen, todo, out = set(), [start], collections.Counter()
    while todo:
        at = todo.pop()
        while at not in seen and FIRST <= at < LAST:
            seen.add(at)
            i = next(md.disasm(IMAGE[at - BASE:at - BASE + 16], at, 1), None)
            if i is None or i.mnemonic == 'int3':
                break
            to = int(i.op_str, 16) if i.op_str.startswith('0x') else 0
            if i.mnemonic == 'ret':
                out[int(i.op_str or '0', 0)] += 1
                break
            if i.mnemonic == 'call' and to in NEVER_RETURN:
                break
            if i.mnemonic == 'jmp':
                table = re.search(r'\*4 \+ (0x[0-9a-f]+)\]', i.op_str)
                for k in range(512 if table else 0):
                    case = int.from_bytes(IMAGE[int(table[1], 16) - BASE + 4 * k:][:4], 'little')
                    if abs(case - start) > 0x20000:
                        break
                    todo.append(case)
                todo.append(to)
                break
            if i.mnemonic[0] == 'j' or i.mnemonic.startswith('loop'):
                todo.append(to)
            at += i.size
    return out


def routines():
    """Our routines that take the place of one of the original's: its address, the name, the ABI, the types of the arguments, the
    type returned and the file (without an ABI: a macro writes it)."""
    texts = {p: open(p, encoding='utf-8').read() for p in glob.glob(os.path.join(R, 'rust', 'src', '**', '*.rs'), recursive=True)}
    ours = {}
    for path, text in texts.items():
        for m in re.finditer(r'extern "(\w+)" fn (\w+)\s*(?:<[^>]*>)?\(([^{;]*?)\)\s*(?:->\s*([^{;]+?))?\s*\{', text):
            ours.setdefault(m[2], (m[1], arguments(m[3]), m[4] or '', os.path.basename(path)))
    places = re.findall(r'Prologue \{ address: (0x[0-9a-f]+), bytes: &\[[^\]]*\] \} => (\w+),', ''.join(texts.values()))
    return [(int(address, 16), name, *ours.get(name, ('', [], '', ''))) for address, name in places]


def main():
    ours, checked, wrong = routines(), 0, []
    for address, name, abi, types, _, path in ours:
        rets = taken_by_the_original(address) if abi else {}
        if rets:  # (none: a routine a macro writes, or one that never returns)
            checked += 1
            if taken_by_ours(abi, types) not in rets:
                wrong.append('%#x %s (%s): extern "%s" with %d arguments takes %d bytes, the original %s' % (address, name, path, abi,
                             len(types), taken_by_ours(abi, types), ' or '.join(str(n) for n in sorted(rets))))
    print('%d of %d routines checked, %d wrong' % (checked, len(ours), len(wrong)))
    print('\n'.join(wrong))
    return 1 if wrong or not checked else 0


if __name__ == '__main__':
    sys.exit(main())
