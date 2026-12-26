"""Where a reader of the machine code takes one field of a record for another: the stores that a routine of the original makes into a
record on its stack while arguments of a call to come are already pushed, so that [esp + X] is not where the frame says. For each one
the true offset in the record, worked out by following esp through every push, pop and call.

It was written on 26/12/2026 after `apply_for_job` (0x69ca00) was found to keep the applicant at +0xa and not at +6 (docs/ERROS_DO_PORTE.md).

Usage: python registros_na_pilha.py [--exe EXE] [0xADDRESS ...] [--all] [--out FILE.json]
       (no address: every routine of ours that has such a store; --all: every store into the records, not only those)
What it does not know: how much an indirect call takes off the stack (it goes back to the level most of the routine is at)."""
import collections
import json
import os
import re
import sys

import capstone
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_OP_REG, X86_REG_ESP

import convencoes

A = sys.argv[1:]
BASE = 0x400000
code = open(convencoes.EXE, 'rb').read()
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = True
taken = {}


def one(at):
    return next(md.disasm(code[at - BASE:at - BASE + 16], at, 1), None)


def pops(start):
    """The bytes the routine at `start` takes off the stack when it returns."""
    if start in taken:
        return taken[start]
    seen, todo, taken[start] = set(), [start], 0
    while todo and len(seen) < 4000:
        at = todo.pop()
        while at not in seen and 0 <= at - BASE < len(code) - 16:
            seen.add(at)
            i = one(at)
            if i is None or i.mnemonic == 'int3':
                break
            to = int(i.op_str, 16) if i.op_str.startswith('0x') else 0
            if i.mnemonic == 'ret':
                taken[start], todo = int(i.op_str or '0', 0), []
                break
            if i.mnemonic == 'jmp':
                todo += [to] if to else []
                break
            if i.mnemonic[0] == 'j':
                todo.append(to)
            at += i.size
    return taken[start]


def stores(start, size):
    """The level of the frame (how far below the entrance esp is for most of the routine), the places it takes the address of, and the
    stores into the frame: address, place, bytes, level of esp, operands."""
    todo, level, leas, out = [(start, 0)], {}, set(), []
    while todo:
        at, d = todo.pop()
        while start <= at < start + size and at not in level:
            i = one(at)
            if i is None:
                break
            level[at], m, next_level = d, i.mnemonic, d
            for k, o in enumerate(i.operands):
                if o.type == X86_OP_MEM and o.mem.base == X86_REG_ESP and o.mem.index == 0:
                    place = d + o.mem.disp
                    if m == 'lea':
                        leas.add(place)
                    elif k == 0 and m in ('mov', 'fst', 'fstp') and place < 0:
                        out.append((at, place, o.size, d, i.op_str))
            if m == 'push':
                next_level = d - 4
            elif m == 'pop':
                next_level = d + 4
            elif m in ('sub', 'add') and i.operands[0].type == X86_OP_REG and i.operands[0].reg == X86_REG_ESP:
                if i.operands[1].type != X86_OP_IMM:
                    return None
                next_level = d + (i.operands[1].imm if m == 'add' else -i.operands[1].imm)
            elif m == 'call':
                if i.operands[0].type == X86_OP_IMM:
                    next_level = d + pops(i.operands[0].imm)
                else:
                    after = one(at + i.size)
                    cleaned = after is not None and after.mnemonic == 'add' and after.op_str.startswith('esp, ')
                    next_level = d if cleaned else collections.Counter(level.values()).most_common(1)[0][0]
            elif m == 'ret':
                break
            elif m[0] == 'j':
                if i.operands[0].type == X86_OP_IMM:
                    todo.append((i.operands[0].imm, d))
                if m == 'jmp':
                    break
            at, d = at + i.size, next_level
    return (collections.Counter(level.values()).most_common(1)[0][0], leas, out) if leas else None


def main():
    text = open(os.path.join(convencoes.R, 'rust', 'src', 'signatures.rs'), encoding='utf-8').read()
    size = {int(a, 16): int(n) for a, n in re.findall(r'^    \((0x[0-9a-f]+), (\d+), ', text, re.M)}
    name = {a: (n, path) for a, n, _abi, _types, _ret, path in convencoes.routines()}
    only, found = {int(x, 16) for x in A if x.startswith('0x')}, {}
    for a, n in sorted(size.items()):
        if a not in name or only and a not in only:
            continue
        got = stores(a, n)
        for at, place, width, level, text in got[2] if got else ():
            record = max((x for x in got[1] if x <= place), default=None)
            waiting = got[0] - level
            if record is not None and place - record <= 0x400 and (waiting > 0 or '--all' in A):
                found.setdefault(a, []).append((hex(at), hex(record), hex(place - record), width, max(waiting, 0), text))
    for a, of in found.items():
        print(hex(a), *name[a])
        for at, record, offset, width, waiting, text in of:
            print('    %s record %s +%s, %d bytes%s: %s' % (at, record, offset, width, ', %d bytes of arguments waiting' % waiting if waiting else '', text))
    print('%d routines, %d stores' % (len(found), sum(map(len, found.values()))))
    if '--out' in A:
        json.dump({hex(a): of for a, of in found.items()}, open(A[A.index('--out') + 1], 'w'), indent=0)


if __name__ == '__main__':
    main()
