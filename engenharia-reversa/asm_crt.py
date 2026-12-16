r"""Transcribes C runtime routines of cm0102.exe into a Rust `global_asm!` block, instruction by instruction (the
x87 math of the VC6 runtime must give the same bits, so it is copied, not rewritten): rust/src/vc6math.rs.

The reachable code of each routine of the call closure of the roots is emitted in address order, with a label at each
branch target, an explicit jump where the next emitted instruction is not the fall-through, the data addresses kept
(the standalone exe maps the original's .rdata/.data at their addresses) and every call or jump out of the closure
through a slot holding the target address (the target is a hooked routine: its Rust version is there). Routines
already hooked to Rust stop the closure.

Usage: python asm_crt.py 0x945ff0 0x945640     (writes rust/src/vc6math.rs and prints the entry points)
       python asm_crt.py --saida rust/src/asm_game.rs --prefixo asmg 0x7c3a40   (a game routine whose stack
       footprint matters: the readers of stack residue after it see the original's frame)
"""
import glob
import os
import re
import sys

import capstone
import pefile

R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PRINCIPAL = R if os.path.isdir(os.path.join(R, 'jogo')) else os.path.normpath(os.path.join(R, '..', '..', '..'))
EXE = os.path.join(PRINCIPAL, 'jogo', 'cm0102.exe')
SAIDA = os.path.join(R, 'rust', 'src', 'vc6math.rs')

pe = pefile.PE(EXE, fast_load=True)
img = pe.get_memory_mapped_image()
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False


def hooked():
    """Routine starts already hooked to Rust (prologues of the tables, and the C runtime's lib(..) hooks)."""
    r = set()
    for p in glob.glob(os.path.join(R, 'rust', 'src', '**', '*.rs'), recursive=True):
        t = open(p, encoding='utf-8').read()
        if os.path.basename(p) == 'vc6math.rs':
            continue
        r |= {int(a, 16) for a in re.findall(r'Prologue \{ address: (0x[0-9a-f]+)', t)}
        r |= {int(a, 16) for a in re.findall(r'\blib\((0x[0-9a-f]+)\)', t)}
        r |= {int(a, 16) for a in re.findall(r'^\s*\((0x[0-9a-f]{6}), \w+', t, re.M)}
    return r


def ins_at(x):
    return next(md.disasm(img[x - 0x400000:x - 0x400000 + 16], x), None)


def reachable(start):
    """{address: instruction} of the code reachable from start inside the routine, and the targets that leave it."""
    seen, todo, out = {}, [start], set()
    while todo:
        x = todo.pop()
        while x not in seen:
            i = ins_at(x)
            if i is None:
                raise SystemExit('no instruction at %#x' % x)
            seen[x] = i
            m, op = i.mnemonic, i.op_str
            if m == 'call' and op.startswith('0x'):
                out.add(int(op, 16))
            if m.startswith('j') and op.startswith('0x'):
                t = int(op, 16)
                if m == 'jmp':
                    if abs(t - start) > 0x3000:
                        out.add(t)
                        break
                    x = t
                    continue
                todo.append(t)
            if m.startswith('j') and not op.startswith('0x'):
                if m == 'jmp':
                    break  # indirect jump: checked below
            if m in ('ret', 'retf') or (m == 'jmp'):
                break
            x += i.size
    return seen, out


def main():
    global SAIDA
    args, prefix, head = sys.argv[1:], 'vc6m', None
    while args and args[0].startswith('--'):
        if args[0] == '--saida':
            SAIDA = os.path.join(R, args[1])
        elif args[0] == '--prefixo':
            prefix = args[1]
        args = args[2:]
    roots = [int(a, 16) for a in args]
    stop = hooked()
    funcs, todo = {}, list(roots)
    while todo:
        f = todo.pop()
        if f in funcs or (f in stop and f not in roots):
            continue
        seen, out = reachable(f)
        funcs[f] = seen
        todo.extend(out)
    code = {}
    for seen in funcs.values():
        code.update(seen)
    for a, i in code.items():
        if i.mnemonic == 'jmp' and not i.op_str.startswith('0x') and '[' in i.op_str and '*' in i.op_str:
            raise SystemExit('jump table at %#x: %s %s (not handled)' % (a, i.mnemonic, i.op_str))
    targets = set(funcs)
    for a, i in code.items():
        if (i.mnemonic.startswith('j') or i.mnemonic == 'call') and i.op_str.startswith('0x'):
            targets.add(int(i.op_str, 16))
    slots = set()
    lines = []
    prev_end = None
    for a in sorted(code):
        i = code[a]
        if prev_end is not None and a != prev_end and prev_last not in ('ret', 'jmp', 'retf'):
            lines.append('    "jmp .Lm_%x",' % prev_end)
        if a in targets or a in funcs:
            if a in funcs:
                lines.append('    ".globl _%s_%x",' % (prefix, a))
                lines.append('    "_%s_%x:",' % (prefix, a))
            lines.append('    ".Lm_%x:",' % a)
        m, op = i.mnemonic, i.op_str
        if (m.startswith('j') or m == 'call') and op.startswith('0x'):
            t = int(op, 16)
            if t in code:
                text = '%s .Lm_%x' % (m, t)
            else:
                if m not in ('call', 'jmp'):
                    raise SystemExit('conditional jump out of the code at %#x' % a)
                slots.add(t)
                text = '%s dword ptr [.Lslot_%x]' % (m, t)
        else:
            op = op.replace('xword ptr', 'tbyte ptr')
            op = re.sub(r'(byte|word|dword|qword) ptr es:\[edi\], (byte|word|dword|qword) ptr \[esi\]', '', op)
            op = re.sub(r'(byte|word|dword|qword) ptr es:\[edi\]', '', op) if m.startswith(('rep', 'stos', 'scas')) else op
            if m == 'pushal':
                m = 'pushad'
            if m == 'popal':
                m = 'popad'
            text = (m + ' ' + op).strip()
        lines.append('    "%s", // %#x' % (text, a))
        prev_end, prev_last = a + i.size, m
    if prefix != 'vc6m':  # local labels unique per block (two blocks may share an object file)
        lines = [l.replace('.Lm_', '.L%sm_' % prefix).replace('.Lslot_', '.L%ss_' % prefix) for l in lines]
    data = ['    ".section .data",'] + ['    ".L%s_%x: .long 0x%x",' % ('slot' if prefix == 'vc6m' else prefix + 's', t, t) for t in sorted(slots)] + ['    ".text",']
    entries = sorted(funcs)
    head = ['//! The C runtime\'s math the engine calls through the x87 (VC6 `_CIpow` and its chain, `_ftol`), transcribed',
            '//! from cm0102.exe by engenharia-reversa/asm_crt.py, instruction by instruction (the bits must be the same).']
    if prefix != 'vc6m':
        head = ['//! Game routines whose stack footprint matters (readers of stack residue run after them), transcribed from',
                '//! cm0102.exe by engenharia-reversa/asm_crt.py instruction by instruction: %s.' % ', '.join('%#x' % r for r in roots)]
    out = head + [
           '//! Generated: do not edit; rerun the tool. Data addresses are the original\'s (mapped by the standalone exe);',
           '//! calls out of the closure go through slots to the hooked Rust routines.',
           '',
           'core::arch::global_asm!(',
           '    ".intel_syntax noprefix",'] + lines + data + [');', '',
           'extern "C" {'] + ['    fn %s_%x();' % (prefix, f) for f in entries] + ['}', '',
           '/// The transcription of the routine at `address` (for the self-test against the original).',
           'pub(crate) fn entry(address: usize) -> usize {',
           '    routines().into_iter().find(|&(a, _)| a == address).map(|(_, f)| f).unwrap_or(0)',
           '}', '',
           '/// The transcribed routines, at their original addresses (standalone exe).',
           'pub(crate) fn routines() -> Vec<(usize, usize)> {',
           '    vec![' + ', '.join('(%#x, %s_%x as *const () as usize)' % (f, prefix, f) for f in entries) + ']',
           '}']
    open(SAIDA, 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
    print('%s: %d routines, %d instructions, %d slots out: %s' % (SAIDA, len(funcs), len(code), len(slots),
          ' '.join('%x' % t for t in sorted(slots))))


if __name__ == '__main__':
    main()
