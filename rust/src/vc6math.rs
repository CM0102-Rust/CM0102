//! The C runtime's math the engine calls through the x87 (VC6 `_CIpow` and its chain, `_ftol`), transcribed
//! from cm0102.exe by engenharia-reversa/asm_crt.py, instruction by instruction (the bits must be the same).
//! Generated: do not edit; rerun the tool. Data addresses are the original's (mapped by the standalone exe);
//! calls out of the closure go through slots to the hooked Rust routines.

core::arch::global_asm!(
    ".intel_syntax noprefix",
    ".globl _vc6m_945640",
    "_vc6m_945640:",
    ".Lm_945640:",
    "push ebp", // 0x945640
    "mov ebp, esp", // 0x945641
    "add esp, -0xc", // 0x945643
    "wait", // 0x945646
    "fnstcw word ptr [ebp - 2]", // 0x945647
    "wait", // 0x94564a
    "mov ax, word ptr [ebp - 2]", // 0x94564b
    "or ah, 0xc", // 0x94564f
    "mov word ptr [ebp - 4], ax", // 0x945652
    "fldcw word ptr [ebp - 4]", // 0x945656
    "fistp qword ptr [ebp - 0xc]", // 0x945659
    "fldcw word ptr [ebp - 2]", // 0x94565c
    "mov eax, dword ptr [ebp - 0xc]", // 0x94565f
    "mov edx, dword ptr [ebp - 8]", // 0x945662
    "leave", // 0x945665
    "ret", // 0x945666
    ".globl _vc6m_945ff0",
    "_vc6m_945ff0:",
    ".Lm_945ff0:",
    "sub esp, 0x10", // 0x945ff0
    "fxch st(1)", // 0x945ff3
    "fstp qword ptr [esp]", // 0x945ff5
    "fst qword ptr [esp + 8]", // 0x945ff8
    "mov eax, dword ptr [esp + 0xc]", // 0x945ffc
    "call .Lm_946012", // 0x946000
    "add esp, 0x10", // 0x946005
    "ret", // 0x946008
    ".globl _vc6m_946012",
    "_vc6m_946012:",
    ".Lm_946012:",
    "mov ecx, eax", // 0x946012
    "push eax", // 0x946014
    "wait", // 0x946015
    "fnstcw word ptr [esp]", // 0x946016
    "cmp word ptr [esp], 0x27f", // 0x946019
    "je .Lm_946026", // 0x94601f
    "call .Lm_94bbe5", // 0x946021
    ".Lm_946026:",
    "and ecx, 0x7ff00000", // 0x946026
    "lea edx, [esp + 8]", // 0x94602c
    "cmp ecx, 0x7ff00000", // 0x946030
    "je .Lm_9460d9", // 0x946036
    "call .Lm_94bc15", // 0x94603c
    "je .Lm_9460d5", // 0x946041
    "test eax, 0x7ff00000", // 0x946047
    "je .Lm_946148", // 0x94604c
    ".Lm_946052:",
    "mov cl, byte ptr [esp + 0xf]", // 0x946052
    "and cl, 0x80", // 0x946056
    "jne .Lm_9461c0", // 0x946059
    ".Lm_94605f:",
    "fyl2x", // 0x94605f
    "call .Lm_94bbd0", // 0x946061
    "cmp cl, 1", // 0x946066
    "jne .Lm_94606d", // 0x946069
    "fchs", // 0x94606b
    ".Lm_94606d:",
    "cmp dword ptr [0xde2f84], 0", // 0x94606d
    "jne .Lm_94bc6e", // 0x946074
    "lea ecx, [0xad6c28]", // 0x94607a
    "mov edx, 0x1d", // 0x946080
    "jmp .Lm_94bcb9", // 0x946085
    ".Lm_94608a:",
    "cmp dword ptr [0xde2f84], 0", // 0x94608a
    "jne .Lm_94bc6e", // 0x946091
    "lea ecx, [0xad6c28]", // 0x946097
    "mov edx, 0x1d", // 0x94609d
    "call .Lm_94bb70", // 0x9460a2
    "pop edx", // 0x9460a7
    "ret", // 0x9460a8
    ".Lm_9460a9:",
    "lea edx, [esp + 8]", // 0x9460a9
    "call .Lm_94bc15", // 0x9460ad
    "test byte ptr [esp + 0x16], 8", // 0x9460b2
    "jne .Lm_9460bc", // 0x9460b7
    "inc ecx", // 0x9460b9
    "jmp .Lm_9460ef", // 0x9460ba
    ".Lm_9460bc:",
    "faddp st(1)", // 0x9460bc
    "mov eax, 1", // 0x9460be
    "jmp .Lm_94608a", // 0x9460c3
    ".Lm_9460c5:",
    "test byte ptr [esp + 0xe], 8", // 0x9460c5
    "jne .Lm_9460bc", // 0x9460ca
    ".Lm_9460cc:",
    "faddp st(1)", // 0x9460cc
    "mov eax, 7", // 0x9460ce
    "jmp .Lm_94608a", // 0x9460d3
    ".Lm_9460d5:",
    "xor ecx, ecx", // 0x9460d5
    "jmp .Lm_9460ef", // 0x9460d7
    ".Lm_9460d9:",
    "xor ecx, ecx", // 0x9460d9
    "and eax, 0xfffff", // 0x9460db
    "or eax, dword ptr [esp + 0x10]", // 0x9460e0
    "jne .Lm_9460a9", // 0x9460e4
    "lea edx, [esp + 8]", // 0x9460e6
    "call .Lm_94bc15", // 0x9460ea
    ".Lm_9460ef:",
    "mov eax, dword ptr [esp + 0xc]", // 0x9460ef
    "mov edx, eax", // 0x9460f3
    "and eax, 0x7ff00000", // 0x9460f5
    "and edx, 0xfffff", // 0x9460fa
    "cmp eax, 0x7ff00000", // 0x946100
    "jne .Lm_94610d", // 0x946105
    "or edx, dword ptr [esp + 8]", // 0x946107
    "jne .Lm_9460c5", // 0x94610b
    ".Lm_94610d:",
    "test ecx, ecx", // 0x94610d
    "jne .Lm_9460cc", // 0x94610f
    "sub esp, 0x74", // 0x946111
    "mov ecx, esp", // 0x946114
    "push ecx", // 0x946116
    "sub esp, 0x10", // 0x946117
    "fstp qword ptr [esp]", // 0x94611a
    "fstp qword ptr [esp + 8]", // 0x94611d
    "wait", // 0x946121
    "fnsave dword ptr [ecx + 8]", // 0x946122
    "call .Lm_94bd5c", // 0x946125
    "add esp, 0x10", // 0x94612a
    "pop ecx", // 0x94612d
    "frstor dword ptr [ecx + 8]", // 0x94612e
    "fld qword ptr [ecx]", // 0x946131
    "add esp, 0x74", // 0x946133
    "test eax, eax", // 0x946136
    "je .Lm_94bc6e", // 0x946138
    "mov eax, 1", // 0x94613e
    "jmp .Lm_94608a", // 0x946143
    ".Lm_946148:",
    "mov eax, dword ptr [esp + 0xc]", // 0x946148
    "and eax, 0xfffff", // 0x94614c
    "or eax, dword ptr [esp + 8]", // 0x946151
    "jne .Lm_946052", // 0x946155
    "fstp st(0)", // 0x94615b
    "mov eax, dword ptr [esp + 0x14]", // 0x94615d
    "test eax, 0x7ff00000", // 0x946161
    "je .Lm_9461a5", // 0x946166
    "call .Lm_9461e5", // 0x946168
    "mov ch, byte ptr [esp + 0xf]", // 0x94616d
    "shr ch, 7", // 0x946171
    "test dword ptr [esp + 0x17], 0x80", // 0x946174
    "je .Lm_946194", // 0x94617c
    "fld tbyte ptr [0xad8f30]", // 0x94617e
    "test ch, cl", // 0x946184
    "je .Lm_94618a", // 0x946186
    "fchs", // 0x946188
    ".Lm_94618a:",
    "mov eax, 2", // 0x94618a
    "jmp .Lm_94608a", // 0x94618f
    ".Lm_946194:",
    "fldz", // 0x946194
    "test ch, cl", // 0x946196
    "je .Lm_94bc6e", // 0x946198
    "fchs", // 0x94619e
    "jmp .Lm_94bc6e", // 0x9461a0
    ".Lm_9461a5:",
    "fstp st(0)", // 0x9461a5
    "and eax, 0xfffff", // 0x9461a7
    "or eax, dword ptr [esp + 0x10]", // 0x9461ac
    "jne .Lm_9461b9", // 0x9461b0
    "fld1", // 0x9461b2
    "jmp .Lm_94bc6e", // 0x9461b4
    ".Lm_9461b9:",
    "fldz", // 0x9461b9
    "jmp .Lm_94bc6e", // 0x9461bb
    ".Lm_9461c0:",
    "fld st(1)", // 0x9461c0
    "call .Lm_9461e5", // 0x9461c2
    "fchs", // 0x9461c7
    "test cl, cl", // 0x9461c9
    "jne .Lm_94605f", // 0x9461cb
    "fstp st(0)", // 0x9461d1
    "fstp st(0)", // 0x9461d3
    "fld tbyte ptr [0xad8fa0]", // 0x9461d5
    "mov eax, 1", // 0x9461db
    "jmp .Lm_94608a", // 0x9461e0
    ".globl _vc6m_9461e5",
    "_vc6m_9461e5:",
    ".Lm_9461e5:",
    "fld st(0)", // 0x9461e5
    "frndint", // 0x9461e7
    "fcomp st(1)", // 0x9461e9
    "mov cl, 0", // 0x9461eb
    "wait", // 0x9461ed
    "fnstsw ax", // 0x9461ee
    "sahf", // 0x9461f0
    "jne .Lm_94620a", // 0x9461f1
    "fmul qword ptr [0xad6c20]", // 0x9461f3
    "inc cl", // 0x9461f9
    "fld st(0)", // 0x9461fb
    "frndint", // 0x9461fd
    "fcompp", // 0x9461ff
    "wait", // 0x946201
    "fnstsw ax", // 0x946202
    "sahf", // 0x946204
    "jne .Lm_946209", // 0x946205
    "inc cl", // 0x946207
    ".Lm_946209:",
    "ret", // 0x946209
    ".Lm_94620a:",
    "fstp st(0)", // 0x94620a
    "ret", // 0x94620c
    ".globl _vc6m_94bb70",
    "_vc6m_94bb70:",
    ".Lm_94bb70:",
    "push ebp", // 0x94bb70
    "mov ebp, esp", // 0x94bb71
    "add esp, -0x20", // 0x94bb73
    "mov dword ptr [ebp - 0x20], eax", // 0x94bb76
    "mov eax, dword ptr [ebp + 0x18]", // 0x94bb79
    "mov dword ptr [ebp - 0x10], eax", // 0x94bb7c
    "mov eax, dword ptr [ebp + 0x1c]", // 0x94bb7f
    "mov dword ptr [ebp - 0xc], eax", // 0x94bb82
    "jmp .Lm_94bb90", // 0x94bb85
    ".globl _vc6m_94bb87",
    "_vc6m_94bb87:",
    ".Lm_94bb87:",
    "push ebp", // 0x94bb87
    "mov ebp, esp", // 0x94bb88
    "add esp, -0x20", // 0x94bb8a
    "mov dword ptr [ebp - 0x20], eax", // 0x94bb8d
    ".Lm_94bb90:",
    "fstp qword ptr [ebp - 8]", // 0x94bb90
    "mov dword ptr [ebp - 0x1c], ecx", // 0x94bb93
    "mov eax, dword ptr [ebp + 0x10]", // 0x94bb96
    "mov ecx, dword ptr [ebp + 0x14]", // 0x94bb99
    "mov dword ptr [ebp - 0x18], eax", // 0x94bb9c
    "mov dword ptr [ebp - 0x14], ecx", // 0x94bb9f
    "lea eax, [ebp + 8]", // 0x94bba2
    "lea ecx, [ebp - 0x20]", // 0x94bba5
    "push eax", // 0x94bba8
    "push ecx", // 0x94bba9
    "push edx", // 0x94bbaa
    "call .Lm_950ecb", // 0x94bbab
    "add esp, 0xc", // 0x94bbb0
    "fld qword ptr [ebp - 8]", // 0x94bbb3
    "cmp word ptr [ebp + 8], 0x27f", // 0x94bbb6
    "je .Lm_94bbc1", // 0x94bbbc
    "fldcw word ptr [ebp + 8]", // 0x94bbbe
    ".Lm_94bbc1:",
    "leave", // 0x94bbc1
    "ret", // 0x94bbc2
    ".globl _vc6m_94bbd0",
    "_vc6m_94bbd0:",
    ".Lm_94bbd0:",
    "fld st(0)", // 0x94bbd0
    "frndint", // 0x94bbd2
    "fsubr st(1), st(0)", // 0x94bbd4
    "fxch st(1)", // 0x94bbd6
    "fchs", // 0x94bbd8
    "f2xm1", // 0x94bbda
    "fld1", // 0x94bbdc
    "faddp st(1)", // 0x94bbde
    "fscale", // 0x94bbe0
    "fstp st(1)", // 0x94bbe2
    "ret", // 0x94bbe4
    ".globl _vc6m_94bbe5",
    "_vc6m_94bbe5:",
    ".Lm_94bbe5:",
    "mov edx, dword ptr [esp + 4]", // 0x94bbe5
    "and edx, 0x300", // 0x94bbe9
    "or edx, 0x7f", // 0x94bbef
    "mov word ptr [esp + 6], dx", // 0x94bbf2
    "fldcw word ptr [esp + 6]", // 0x94bbf7
    "ret", // 0x94bbfb
    ".globl _vc6m_94bc15",
    "_vc6m_94bc15:",
    ".Lm_94bc15:",
    "mov eax, dword ptr [edx + 4]", // 0x94bc15
    "and eax, 0x7ff00000", // 0x94bc18
    "cmp eax, 0x7ff00000", // 0x94bc1d
    "je .Lm_94bc27", // 0x94bc22
    "fld qword ptr [edx]", // 0x94bc24
    "ret", // 0x94bc26
    ".Lm_94bc27:",
    "mov eax, dword ptr [edx + 4]", // 0x94bc27
    "sub esp, 0xa", // 0x94bc2a
    "or eax, 0x7fff0000", // 0x94bc2d
    "mov dword ptr [esp + 6], eax", // 0x94bc32
    "mov eax, dword ptr [edx + 4]", // 0x94bc36
    "mov ecx, dword ptr [edx]", // 0x94bc39
    "shld eax, ecx, 0xb", // 0x94bc3b
    "shl ecx, 0xb", // 0x94bc3f
    "mov dword ptr [esp + 4], eax", // 0x94bc42
    "mov dword ptr [esp], ecx", // 0x94bc46
    "fld tbyte ptr [esp]", // 0x94bc49
    "add esp, 0xa", // 0x94bc4c
    "test eax, 0", // 0x94bc4f
    "mov eax, dword ptr [edx + 4]", // 0x94bc54
    "ret", // 0x94bc57
    ".globl _vc6m_94bc6e",
    "_vc6m_94bc6e:",
    ".Lm_94bc6e:",
    "cmp word ptr [esp], 0x27f", // 0x94bc6e
    "je .Lm_94bc79", // 0x94bc74
    "fldcw word ptr [esp]", // 0x94bc76
    ".Lm_94bc79:",
    "pop edx", // 0x94bc79
    "ret", // 0x94bc7a
    ".globl _vc6m_94bcb9",
    "_vc6m_94bcb9:",
    ".Lm_94bcb9:",
    "sub esp, 8", // 0x94bcb9
    "fst qword ptr [esp]", // 0x94bcbc
    "mov eax, dword ptr [esp + 4]", // 0x94bcbf
    "add esp, 8", // 0x94bcc3
    "and eax, 0x7ff00000", // 0x94bcc6
    "je .Lm_94bd0a", // 0x94bccb
    "cmp eax, 0x7ff00000", // 0x94bccd
    "je .Lm_94bd33", // 0x94bcd2
    "mov ax, word ptr [esp]", // 0x94bcd4
    "cmp ax, 0x27f", // 0x94bcd8
    "je .Lm_94bd08", // 0x94bcdc
    "and ax, 0x20", // 0x94bcde
    "jne .Lm_94bd05", // 0x94bce2
    "wait", // 0x94bce4
    "fnstsw ax", // 0x94bce5
    "and ax, 0x20", // 0x94bce7
    "je .Lm_94bd05", // 0x94bceb
    "mov eax, 8", // 0x94bced
    ".Lm_94bcf2:",
    "cmp edx, 0x1d", // 0x94bcf2
    "je .Lm_94bcfe", // 0x94bcf5
    "call .Lm_94bb87", // 0x94bcf7
    "pop edx", // 0x94bcfc
    "ret", // 0x94bcfd
    ".Lm_94bcfe:",
    "call .Lm_94bb70", // 0x94bcfe
    "pop edx", // 0x94bd03
    "ret", // 0x94bd04
    ".Lm_94bd05:",
    "fldcw word ptr [esp]", // 0x94bd05
    ".Lm_94bd08:",
    "pop edx", // 0x94bd08
    "ret", // 0x94bd09
    ".Lm_94bd0a:",
    "fld qword ptr [0x9715dc]", // 0x94bd0a
    "fxch st(1)", // 0x94bd10
    "fscale", // 0x94bd12
    "fstp st(1)", // 0x94bd14
    "fld st(0)", // 0x94bd16
    "fabs", // 0x94bd18
    "fcomp qword ptr [0x9715cc]", // 0x94bd1a
    "wait", // 0x94bd20
    "fnstsw ax", // 0x94bd21
    "sahf", // 0x94bd23
    "mov eax, 4", // 0x94bd24
    "jae .Lm_94bcf2", // 0x94bd29
    "fmul qword ptr [0x9715ec]", // 0x94bd2b
    "jmp .Lm_94bcf2", // 0x94bd31
    ".Lm_94bd33:",
    "fld qword ptr [0x9715d4]", // 0x94bd33
    "fxch st(1)", // 0x94bd39
    "fscale", // 0x94bd3b
    "fstp st(1)", // 0x94bd3d
    "fld st(0)", // 0x94bd3f
    "fabs", // 0x94bd41
    "fcomp qword ptr [0x9715c4]", // 0x94bd43
    "wait", // 0x94bd49
    "fnstsw ax", // 0x94bd4a
    "sahf", // 0x94bd4c
    "mov eax, 3", // 0x94bd4d
    "jbe .Lm_94bcf2", // 0x94bd52
    "fmul qword ptr [0x9715e4]", // 0x94bd54
    "jmp .Lm_94bcf2", // 0x94bd5a
    ".globl _vc6m_94bd5c",
    "_vc6m_94bd5c:",
    ".Lm_94bd5c:",
    "push ebp", // 0x94bd5c
    "mov ebp, esp", // 0x94bd5d
    "push ecx", // 0x94bd5f
    "push ecx", // 0x94bd60
    "fld qword ptr [ebp + 8]", // 0x94bd61
    "fcomp qword ptr [0x9689a0]", // 0x94bd64
    "fld qword ptr [ebp + 8]", // 0x94bd6a
    "push esi", // 0x94bd6d
    "xor edx, edx", // 0x94bd6e
    "xor esi, esi", // 0x94bd70
    "fnstsw ax", // 0x94bd72
    "sahf", // 0x94bd74
    "jae .Lm_94bd79", // 0x94bd75
    "fchs", // 0x94bd77
    ".Lm_94bd79:",
    "fstp qword ptr [ebp - 8]", // 0x94bd79
    "mov eax, 0x7ff00000", // 0x94bd7c
    "mov ecx, 0xfff00000", // 0x94bd81
    "cmp dword ptr [ebp + 0x14], eax", // 0x94bd86
    "jne .Lm_94bdbf", // 0x94bd89
    "cmp dword ptr [ebp + 0x10], edx", // 0x94bd8b
    "jne .Lm_94bde7", // 0x94bd8e
    "fld qword ptr [ebp - 8]", // 0x94bd90
    "fcomp qword ptr [0x967890]", // 0x94bd93
    "fnstsw ax", // 0x94bd99
    "sahf", // 0x94bd9b
    "ja .Lm_94be03", // 0x94bd9c
    "fld qword ptr [ebp - 8]", // 0x94bd9e
    "fcomp qword ptr [0x967890]", // 0x94bda1
    "fnstsw ax", // 0x94bda7
    "sahf", // 0x94bda9
    "jb .Lm_94be19", // 0x94bdaa
    ".Lm_94bdac:",
    "fld qword ptr [0xad9808]", // 0x94bdac
    "mov eax, dword ptr [ebp + 0x18]", // 0x94bdb2
    "push 1", // 0x94bdb5
    "pop esi", // 0x94bdb7
    "fstp qword ptr [eax]", // 0x94bdb8
    "jmp .Lm_94be87", // 0x94bdba
    ".Lm_94bdbf:",
    "cmp dword ptr [ebp + 0x14], ecx", // 0x94bdbf
    "jne .Lm_94bde7", // 0x94bdc2
    "cmp dword ptr [ebp + 0x10], edx", // 0x94bdc4
    "jne .Lm_94bde7", // 0x94bdc7
    "fld qword ptr [ebp - 8]", // 0x94bdc9
    "fcomp qword ptr [0x967890]", // 0x94bdcc
    "fnstsw ax", // 0x94bdd2
    "sahf", // 0x94bdd4
    "ja .Lm_94be19", // 0x94bdd5
    "fld qword ptr [ebp - 8]", // 0x94bdd7
    "fcomp qword ptr [0x967890]", // 0x94bdda
    "fnstsw ax", // 0x94bde0
    "sahf", // 0x94bde2
    "jae .Lm_94bdac", // 0x94bde3
    "jmp .Lm_94be03", // 0x94bde5
    ".Lm_94bde7:",
    "cmp dword ptr [ebp + 0xc], eax", // 0x94bde7
    "jne .Lm_94be1d", // 0x94bdea
    "cmp dword ptr [ebp + 8], edx", // 0x94bdec
    "jne .Lm_94be87", // 0x94bdef
    "fld qword ptr [ebp + 0x10]", // 0x94bdf5
    "fcomp qword ptr [0x9689a0]", // 0x94bdf8
    "fnstsw ax", // 0x94bdfe
    "sahf", // 0x94be00
    "jbe .Lm_94be0b", // 0x94be01
    ".Lm_94be03:",
    "fld qword ptr [0xad9800]", // 0x94be03
    "jmp .Lm_94be82", // 0x94be09
    ".Lm_94be0b:",
    "fld qword ptr [ebp + 0x10]", // 0x94be0b
    "fcomp qword ptr [0x9689a0]", // 0x94be0e
    "fnstsw ax", // 0x94be14
    "sahf", // 0x94be16
    "jae .Lm_94be80", // 0x94be17
    ".Lm_94be19:",
    "fldz", // 0x94be19
    "jmp .Lm_94be82", // 0x94be1b
    ".Lm_94be1d:",
    "cmp dword ptr [ebp + 0xc], ecx", // 0x94be1d
    "jne .Lm_94be87", // 0x94be20
    "cmp dword ptr [ebp + 8], edx", // 0x94be22
    "jne .Lm_94be87", // 0x94be25
    "fld qword ptr [ebp + 0x10]", // 0x94be27
    "push ecx", // 0x94be2a
    "push ecx", // 0x94be2b
    "fstp qword ptr [esp]", // 0x94be2c
    "call .Lm_94be8c", // 0x94be2f
    "fld qword ptr [ebp + 0x10]", // 0x94be34
    "fcomp qword ptr [0x9689a0]", // 0x94be37
    "pop ecx", // 0x94be3d
    "pop ecx", // 0x94be3e
    "mov ecx, eax", // 0x94be3f
    "fnstsw ax", // 0x94be41
    "sahf", // 0x94be43
    "jbe .Lm_94be5b", // 0x94be44
    "fld qword ptr [0xad9800]", // 0x94be46
    "cmp ecx, 1", // 0x94be4c
    "jne .Lm_94be53", // 0x94be4f
    "fchs", // 0x94be51
    ".Lm_94be53:",
    "fstp qword ptr [ebp + 0x10]", // 0x94be53
    "fld qword ptr [ebp + 0x10]", // 0x94be56
    "jmp .Lm_94be82", // 0x94be59
    ".Lm_94be5b:",
    "fld qword ptr [ebp + 0x10]", // 0x94be5b
    "fcomp qword ptr [0x9689a0]", // 0x94be5e
    "fnstsw ax", // 0x94be64
    "sahf", // 0x94be66
    "jae .Lm_94be80", // 0x94be67
    "cmp ecx, 1", // 0x94be69
    "jne .Lm_94be76", // 0x94be6c
    "fld qword ptr [0xad9820]", // 0x94be6e
    "jmp .Lm_94be78", // 0x94be74
    ".Lm_94be76:",
    "fldz", // 0x94be76
    ".Lm_94be78:",
    "fstp qword ptr [ebp + 0x10]", // 0x94be78
    "fld qword ptr [ebp + 0x10]", // 0x94be7b
    "jmp .Lm_94be82", // 0x94be7e
    ".Lm_94be80:",
    "fld1", // 0x94be80
    ".Lm_94be82:",
    "mov eax, dword ptr [ebp + 0x18]", // 0x94be82
    "fstp qword ptr [eax]", // 0x94be85
    ".Lm_94be87:",
    "mov eax, esi", // 0x94be87
    "pop esi", // 0x94be89
    "leave", // 0x94be8a
    "ret", // 0x94be8b
    ".globl _vc6m_94be8c",
    "_vc6m_94be8c:",
    ".Lm_94be8c:",
    "push ebp", // 0x94be8c
    "mov ebp, esp", // 0x94be8d
    "push ecx", // 0x94be8f
    "push ecx", // 0x94be90
    "fld qword ptr [ebp + 8]", // 0x94be91
    "push ecx", // 0x94be94
    "push ecx", // 0x94be95
    "fstp qword ptr [esp]", // 0x94be96
    "call .Lm_9510f1", // 0x94be99
    "pop ecx", // 0x94be9e
    "test al, 0x90", // 0x94be9f
    "pop ecx", // 0x94bea1
    "jne .Lm_94beed", // 0x94bea2
    "fld qword ptr [ebp + 8]", // 0x94bea4
    "push ecx", // 0x94bea7
    "push ecx", // 0x94bea8
    "fstp qword ptr [esp]", // 0x94bea9
    "call .Lm_9510df", // 0x94beac
    "fstp qword ptr [ebp - 8]", // 0x94beb1
    "fld qword ptr [ebp - 8]", // 0x94beb4
    "fcomp qword ptr [ebp + 8]", // 0x94beb7
    "pop ecx", // 0x94beba
    "pop ecx", // 0x94bebb
    "fnstsw ax", // 0x94bebc
    "sahf", // 0x94bebe
    "jne .Lm_94beed", // 0x94bebf
    "fld qword ptr [ebp + 8]", // 0x94bec1
    "fdiv qword ptr [0x968950]", // 0x94bec4
    "push ecx", // 0x94beca
    "push ecx", // 0x94becb
    "fstp qword ptr [ebp + 8]", // 0x94becc
    "fld qword ptr [ebp + 8]", // 0x94becf
    "fstp qword ptr [esp]", // 0x94bed2
    "call .Lm_9510df", // 0x94bed5
    "fcomp qword ptr [ebp + 8]", // 0x94beda
    "pop ecx", // 0x94bedd
    "pop ecx", // 0x94bede
    "fnstsw ax", // 0x94bedf
    "sahf", // 0x94bee1
    "jne .Lm_94bee8", // 0x94bee2
    "push 2", // 0x94bee4
    "jmp .Lm_94beea", // 0x94bee6
    ".Lm_94bee8:",
    "push 1", // 0x94bee8
    ".Lm_94beea:",
    "pop eax", // 0x94beea
    "leave", // 0x94beeb
    "ret", // 0x94beec
    ".Lm_94beed:",
    "xor eax, eax", // 0x94beed
    "leave", // 0x94beef
    "ret", // 0x94bef0
    ".globl _vc6m_950ecb",
    "_vc6m_950ecb:",
    ".Lm_950ecb:",
    "push ebp", // 0x950ecb
    "mov ebp, esp", // 0x950ecc
    "sub esp, 0x58", // 0x950ece
    "mov eax, dword ptr [ebp + 0x10]", // 0x950ed1
    "push ebx", // 0x950ed4
    "push esi", // 0x950ed5
    "mov esi, dword ptr [ebp + 0xc]", // 0x950ed6
    "movzx ecx, word ptr [eax]", // 0x950ed9
    "mov eax, dword ptr [esi]", // 0x950edc
    "push edi", // 0x950ede
    "dec eax", // 0x950edf
    "mov dword ptr [ebp + 0x10], ecx", // 0x950ee0
    "je .Lm_950f10", // 0x950ee3
    "dec eax", // 0x950ee5
    "je .Lm_950f0c", // 0x950ee6
    "dec eax", // 0x950ee8
    "je .Lm_950f08", // 0x950ee9
    "dec eax", // 0x950eeb
    "je .Lm_950f04", // 0x950eec
    "dec eax", // 0x950eee
    "je .Lm_950f10", // 0x950eef
    "dec eax", // 0x950ef1
    "dec eax", // 0x950ef2
    "je .Lm_950efc", // 0x950ef3
    "dec eax", // 0x950ef5
    "jne .Lm_950f66", // 0x950ef6
    "push 0x10", // 0x950ef8
    "jmp .Lm_950f12", // 0x950efa
    ".Lm_950efc:",
    "mov dword ptr [esi], 1", // 0x950efc
    "jmp .Lm_950f66", // 0x950f02
    ".Lm_950f04:",
    "push 0x12", // 0x950f04
    "jmp .Lm_950f12", // 0x950f06
    ".Lm_950f08:",
    "push 0x11", // 0x950f08
    "jmp .Lm_950f12", // 0x950f0a
    ".Lm_950f0c:",
    "push 4", // 0x950f0c
    "jmp .Lm_950f12", // 0x950f0e
    ".Lm_950f10:",
    "push 8", // 0x950f10
    ".Lm_950f12:",
    "pop ebx", // 0x950f12
    "lea edi, [esi + 0x18]", // 0x950f13
    "push ecx", // 0x950f16
    "push edi", // 0x950f17
    "push ebx", // 0x950f18
    "call .Lm_952c85", // 0x950f19
    "add esp, 0xc", // 0x950f1e
    "test eax, eax", // 0x950f21
    "jne .Lm_950f66", // 0x950f23
    "mov eax, dword ptr [ebp + 8]", // 0x950f25
    "cmp eax, 0x10", // 0x950f28
    "je .Lm_950f3d", // 0x950f2b
    "cmp eax, 0x16", // 0x950f2d
    "je .Lm_950f3d", // 0x950f30
    "cmp eax, 0x1d", // 0x950f32
    "je .Lm_950f3d", // 0x950f35
    "and dword ptr [ebp - 0x20], 0xfffffffe", // 0x950f37
    "jmp .Lm_950f4f", // 0x950f3b
    ".Lm_950f3d:",
    "mov ecx, dword ptr [ebp - 0x20]", // 0x950f3d
    "fld qword ptr [esi + 0x10]", // 0x950f40
    "and ecx, 0xffffffe3", // 0x950f43
    "fstp qword ptr [ebp - 0x30]", // 0x950f46
    "or ecx, 3", // 0x950f49
    "mov dword ptr [ebp - 0x20], ecx", // 0x950f4c
    ".Lm_950f4f:",
    "lea ecx, [esi + 8]", // 0x950f4f
    "push edi", // 0x950f52
    "push ecx", // 0x950f53
    "push eax", // 0x950f54
    "lea eax, [ebp + 0x10]", // 0x950f55
    "push ebx", // 0x950f58
    "push eax", // 0x950f59
    "lea eax, [ebp - 0x58]", // 0x950f5a
    "push eax", // 0x950f5d
    "call .Lm_9529d2", // 0x950f5e
    "add esp, 0x18", // 0x950f63
    ".Lm_950f66:",
    "push 0xffff", // 0x950f66
    "push dword ptr [ebp + 0x10]", // 0x950f6b
    "call .Lm_952ee2", // 0x950f6e
    "cmp dword ptr [esi], 8", // 0x950f73
    "pop ecx", // 0x950f76
    "pop ecx", // 0x950f77
    "je .Lm_950f8e", // 0x950f78
    "cmp dword ptr [0xad9978], 0", // 0x950f7a
    "jne .Lm_950f8e", // 0x950f81
    "push esi", // 0x950f83
    "call .Lm_952ec2", // 0x950f84
    "test eax, eax", // 0x950f89
    "pop ecx", // 0x950f8b
    "jne .Lm_950f96", // 0x950f8c
    ".Lm_950f8e:",
    "push dword ptr [esi]", // 0x950f8e
    "call .Lm_952e9c", // 0x950f90
    "pop ecx", // 0x950f95
    ".Lm_950f96:",
    "pop edi", // 0x950f96
    "pop esi", // 0x950f97
    "pop ebx", // 0x950f98
    "leave", // 0x950f99
    "ret", // 0x950f9a
    ".globl _vc6m_950f9b",
    "_vc6m_950f9b:",
    ".Lm_950f9b:",
    "push ebp", // 0x950f9b
    "mov ebp, esp", // 0x950f9c
    "push ecx", // 0x950f9e
    "push ecx", // 0x950f9f
    "mov eax, dword ptr [ebp + 0x10]", // 0x950fa0
    "mov ecx, dword ptr [ebp + 0xe]", // 0x950fa3
    "fld qword ptr [ebp + 8]", // 0x950fa6
    "add eax, 0x3fe", // 0x950fa9
    "and cx, 0x800f", // 0x950fae
    "fstp qword ptr [ebp - 8]", // 0x950fb3
    "shl eax, 4", // 0x950fb6
    "or eax, ecx", // 0x950fb9
    "mov word ptr [ebp - 2], ax", // 0x950fbb
    "fld qword ptr [ebp - 8]", // 0x950fbf
    "leave", // 0x950fc2
    "ret", // 0x950fc3
    ".globl _vc6m_950fc4",
    "_vc6m_950fc4:",
    ".Lm_950fc4:",
    "push ebp", // 0x950fc4
    "mov ebp, esp", // 0x950fc5
    "xor edx, edx", // 0x950fc7
    "cmp dword ptr [ebp + 0xc], 0x7ff00000", // 0x950fc9
    "jne .Lm_950fdb", // 0x950fd0
    "cmp dword ptr [ebp + 8], edx", // 0x950fd2
    "jne .Lm_950fed", // 0x950fd5
    "push 1", // 0x950fd7
    "jmp .Lm_951017", // 0x950fd9
    ".Lm_950fdb:",
    "cmp dword ptr [ebp + 0xc], 0xfff00000", // 0x950fdb
    "jne .Lm_950fed", // 0x950fe2
    "cmp dword ptr [ebp + 8], edx", // 0x950fe4
    "jne .Lm_950fed", // 0x950fe7
    "push 2", // 0x950fe9
    "jmp .Lm_951017", // 0x950feb
    ".Lm_950fed:",
    "mov ecx, dword ptr [ebp + 0xe]", // 0x950fed
    "mov eax, 0x7ff8", // 0x950ff0
    "and ecx, eax", // 0x950ff5
    "cmp cx, ax", // 0x950ff7
    "jne .Lm_951000", // 0x950ffa
    "push 3", // 0x950ffc
    "jmp .Lm_951017", // 0x950ffe
    ".Lm_951000:",
    "cmp cx, 0x7ff0", // 0x951000
    "jne .Lm_95101a", // 0x951005
    "test dword ptr [ebp + 0xc], 0x7ffff", // 0x951007
    "jne .Lm_951015", // 0x95100e
    "cmp dword ptr [ebp + 8], edx", // 0x951010
    "je .Lm_95101a", // 0x951013
    ".Lm_951015:",
    "push 4", // 0x951015
    ".Lm_951017:",
    "pop eax", // 0x951017
    "pop ebp", // 0x951018
    "ret", // 0x951019
    ".Lm_95101a:",
    "xor eax, eax", // 0x95101a
    "pop ebp", // 0x95101c
    "ret", // 0x95101d
    ".globl _vc6m_95101e",
    "_vc6m_95101e:",
    ".Lm_95101e:",
    "push ebp", // 0x95101e
    "mov ebp, esp", // 0x95101f
    "push ecx", // 0x951021
    "push ecx", // 0x951022
    "fld qword ptr [ebp + 8]", // 0x951023
    "fcomp qword ptr [0x9689a0]", // 0x951026
    "push esi", // 0x95102c
    "fnstsw ax", // 0x95102d
    "sahf", // 0x95102f
    "jne .Lm_95103e", // 0x951030
    "fldz", // 0x951032
    "xor esi, esi", // 0x951034
    "fstp qword ptr [ebp - 8]", // 0x951036
    "jmp .Lm_9510d4", // 0x951039
    ".Lm_95103e:",
    "xor ecx, ecx", // 0x95103e
    "test word ptr [ebp + 0xe], 0x7ff0", // 0x951040
    "jne .Lm_9510ad", // 0x951046
    "test dword ptr [ebp + 0xc], 0xfffff", // 0x951048
    "jne .Lm_951056", // 0x95104f
    "cmp dword ptr [ebp + 8], ecx", // 0x951051
    "je .Lm_9510ad", // 0x951054
    ".Lm_951056:",
    "fld qword ptr [ebp + 8]", // 0x951056
    "fcomp qword ptr [0x9689a0]", // 0x951059
    "mov esi, 0xfffffc03", // 0x95105f
    "fnstsw ax", // 0x951064
    "sahf", // 0x951066
    "jae .Lm_95106e", // 0x951067
    "push 1", // 0x951069
    "pop eax", // 0x95106b
    "jmp .Lm_951070", // 0x95106c
    ".Lm_95106e:",
    "xor eax, eax", // 0x95106e
    ".Lm_951070:",
    "test byte ptr [ebp + 0xe], 0x10", // 0x951070
    "jne .Lm_951089", // 0x951074
    "shl dword ptr [ebp + 0xc], 1", // 0x951076
    "test byte ptr [ebp + 0xb], 0x80", // 0x951079
    "je .Lm_951083", // 0x95107d
    "or dword ptr [ebp + 0xc], 1", // 0x95107f
    ".Lm_951083:",
    "shl dword ptr [ebp + 8], 1", // 0x951083
    "dec esi", // 0x951086
    "jmp .Lm_951070", // 0x951087
    ".Lm_951089:",
    "and word ptr [ebp + 0xe], 0xffef", // 0x951089
    "cmp eax, ecx", // 0x95108f
    "je .Lm_951097", // 0x951091
    "or byte ptr [ebp + 0xf], 0x80", // 0x951093
    ".Lm_951097:",
    "fld qword ptr [ebp + 8]", // 0x951097
    "push ecx", // 0x95109a
    "push ecx", // 0x95109b
    "push ecx", // 0x95109c
    "fstp qword ptr [esp]", // 0x95109d
    "call .Lm_950f9b", // 0x9510a0
    "fstp qword ptr [ebp - 8]", // 0x9510a5
    "add esp, 0xc", // 0x9510a8
    "jmp .Lm_9510d4", // 0x9510ab
    ".Lm_9510ad:",
    "fld qword ptr [ebp + 8]", // 0x9510ad
    "push ecx", // 0x9510b0
    "push ecx", // 0x9510b1
    "push ecx", // 0x9510b2
    "fstp qword ptr [esp]", // 0x9510b3
    "call .Lm_950f9b", // 0x9510b6
    "mov eax, dword ptr [ebp + 0xe]", // 0x9510bb
    "add esp, 0xc", // 0x9510be
    "fstp qword ptr [ebp - 8]", // 0x9510c1
    "shr eax, 4", // 0x9510c4
    "and ax, 0x7ff", // 0x9510c7
    "movsx esi, ax", // 0x9510cb
    "sub esi, 0x3fe", // 0x9510ce
    ".Lm_9510d4:",
    "mov eax, dword ptr [ebp + 0x10]", // 0x9510d4
    "fld qword ptr [ebp - 8]", // 0x9510d7
    "mov dword ptr [eax], esi", // 0x9510da
    "pop esi", // 0x9510dc
    "leave", // 0x9510dd
    "ret", // 0x9510de
    ".globl _vc6m_9510df",
    "_vc6m_9510df:",
    ".Lm_9510df:",
    "push ebp", // 0x9510df
    "mov ebp, esp", // 0x9510e0
    "push ecx", // 0x9510e2
    "push ecx", // 0x9510e3
    "fld qword ptr [ebp + 8]", // 0x9510e4
    "frndint", // 0x9510e7
    "fstp qword ptr [ebp - 8]", // 0x9510e9
    "fld qword ptr [ebp - 8]", // 0x9510ec
    "leave", // 0x9510ef
    "ret", // 0x9510f0
    ".globl _vc6m_9510f1",
    "_vc6m_9510f1:",
    ".Lm_9510f1:",
    "push ebp", // 0x9510f1
    "mov ebp, esp", // 0x9510f2
    "mov eax, dword ptr [ebp + 0xe]", // 0x9510f4
    "mov ecx, 0x7ff0", // 0x9510f7
    "mov edx, eax", // 0x9510fc
    "and edx, ecx", // 0x9510fe
    "cmp dx, cx", // 0x951100
    "jne .Lm_951131", // 0x951103
    "fld qword ptr [ebp + 8]", // 0x951105
    "push ecx", // 0x951108
    "push ecx", // 0x951109
    "fstp qword ptr [esp]", // 0x95110a
    "call .Lm_950fc4", // 0x95110d
    "pop ecx", // 0x951112
    "dec eax", // 0x951113
    "pop ecx", // 0x951114
    "je .Lm_95112a", // 0x951115
    "dec eax", // 0x951117
    "je .Lm_951126", // 0x951118
    "dec eax", // 0x95111a
    "je .Lm_951122", // 0x95111b
    "push 1", // 0x95111d
    ".Lm_95111f:",
    "pop eax", // 0x95111f
    "pop ebp", // 0x951120
    "ret", // 0x951121
    ".Lm_951122:",
    "push 2", // 0x951122
    "jmp .Lm_95111f", // 0x951124
    ".Lm_951126:",
    "push 4", // 0x951126
    "jmp .Lm_95111f", // 0x951128
    ".Lm_95112a:",
    "mov eax, 0x200", // 0x95112a
    "pop ebp", // 0x95112f
    "ret", // 0x951130
    ".Lm_951131:",
    "and eax, 0x8000", // 0x951131
    "test dx, dx", // 0x951136
    "mov ecx, eax", // 0x951139
    "jne .Lm_95115b", // 0x95113b
    "test dword ptr [ebp + 0xc], 0xfffff", // 0x95113d
    "jne .Lm_95114c", // 0x951144
    "cmp dword ptr [ebp + 8], 0", // 0x951146
    "je .Lm_95115b", // 0x95114a
    ".Lm_95114c:",
    "mov eax, ecx", // 0x95114c
    "neg eax", // 0x95114e
    "sbb eax, eax", // 0x951150
    "and al, 0x90", // 0x951152
    "add eax, 0x80", // 0x951154
    "pop ebp", // 0x951159
    "ret", // 0x95115a
    ".Lm_95115b:",
    "fld qword ptr [ebp + 8]", // 0x95115b
    "fcomp qword ptr [0x9689a0]", // 0x95115e
    "fnstsw ax", // 0x951164
    "sahf", // 0x951166
    "mov eax, ecx", // 0x951167
    "jne .Lm_951176", // 0x951169
    "neg eax", // 0x95116b
    "sbb eax, eax", // 0x95116d
    "and al, 0xe0", // 0x95116f
    "add eax, 0x40", // 0x951171
    "pop ebp", // 0x951174
    "ret", // 0x951175
    ".Lm_951176:",
    "neg eax", // 0x951176
    "sbb eax, eax", // 0x951178
    "and al, 8", // 0x95117a
    "add eax, 0x100", // 0x95117c
    "pop ebp", // 0x951181
    "ret", // 0x951182
    ".globl _vc6m_9529d2",
    "_vc6m_9529d2:",
    ".Lm_9529d2:",
    "push ebp", // 0x9529d2
    "mov ebp, esp", // 0x9529d3
    "mov ecx, dword ptr [ebp + 8]", // 0x9529d5
    "xor eax, eax", // 0x9529d8
    "push ebx", // 0x9529da
    "push esi", // 0x9529db
    "mov dword ptr [ecx + 4], eax", // 0x9529dc
    "mov ecx, dword ptr [ebp + 8]", // 0x9529df
    "push edi", // 0x9529e2
    "push 1", // 0x9529e3
    "mov dword ptr [ecx + 8], eax", // 0x9529e5
    "mov ecx, dword ptr [ebp + 8]", // 0x9529e8
    "pop ebx", // 0x9529eb
    "mov dword ptr [ecx + 0xc], eax", // 0x9529ec
    "mov cl, byte ptr [ebp + 0x10]", // 0x9529ef
    "test cl, 0x10", // 0x9529f2
    "je .Lm_952a04", // 0x9529f5
    "mov eax, dword ptr [ebp + 8]", // 0x9529f7
    "mov dword ptr [ebp + 0x10], 0xc000008f", // 0x9529fa
    "or dword ptr [eax + 4], ebx", // 0x952a01
    ".Lm_952a04:",
    "test cl, 2", // 0x952a04
    "je .Lm_952a17", // 0x952a07
    "mov eax, dword ptr [ebp + 8]", // 0x952a09
    "mov dword ptr [ebp + 0x10], 0xc0000093", // 0x952a0c
    "or dword ptr [eax + 4], 2", // 0x952a13
    ".Lm_952a17:",
    "test bl, cl", // 0x952a17
    "je .Lm_952a29", // 0x952a19
    "mov eax, dword ptr [ebp + 8]", // 0x952a1b
    "mov dword ptr [ebp + 0x10], 0xc0000091", // 0x952a1e
    "or dword ptr [eax + 4], 4", // 0x952a25
    ".Lm_952a29:",
    "test cl, 4", // 0x952a29
    "je .Lm_952a3c", // 0x952a2c
    "mov eax, dword ptr [ebp + 8]", // 0x952a2e
    "mov dword ptr [ebp + 0x10], 0xc000008e", // 0x952a31
    "or dword ptr [eax + 4], 8", // 0x952a38
    ".Lm_952a3c:",
    "test cl, 8", // 0x952a3c
    "je .Lm_952a4f", // 0x952a3f
    "mov eax, dword ptr [ebp + 8]", // 0x952a41
    "mov dword ptr [ebp + 0x10], 0xc0000090", // 0x952a44
    "or dword ptr [eax + 4], 0x10", // 0x952a4b
    ".Lm_952a4f:",
    "mov esi, dword ptr [ebp + 0xc]", // 0x952a4f
    "mov eax, dword ptr [ebp + 8]", // 0x952a52
    "push 2", // 0x952a55
    "mov ecx, dword ptr [esi]", // 0x952a57
    "mov edx, dword ptr [eax + 8]", // 0x952a59
    "not ecx", // 0x952a5c
    "and ecx, ebx", // 0x952a5e
    "and edx, 0xffffffef", // 0x952a60
    "shl ecx, 4", // 0x952a63
    "or ecx, edx", // 0x952a66
    "pop edi", // 0x952a68
    "mov dword ptr [eax + 8], ecx", // 0x952a69
    "mov ecx, dword ptr [esi]", // 0x952a6c
    "mov eax, dword ptr [ebp + 8]", // 0x952a6e
    "not ecx", // 0x952a71
    "mov edx, dword ptr [eax + 8]", // 0x952a73
    "and ecx, 4", // 0x952a76
    "shl ecx, 1", // 0x952a79
    "and edx, 0xfffffff7", // 0x952a7b
    "or ecx, edx", // 0x952a7e
    "mov dword ptr [eax + 8], ecx", // 0x952a80
    "mov ecx, dword ptr [esi]", // 0x952a83
    "mov eax, dword ptr [ebp + 8]", // 0x952a85
    "not ecx", // 0x952a88
    "mov edx, dword ptr [eax + 8]", // 0x952a8a
    "shr ecx, 1", // 0x952a8d
    "and ecx, 4", // 0x952a8f
    "and edx, 0xfffffffb", // 0x952a92
    "or ecx, edx", // 0x952a95
    "mov dword ptr [eax + 8], ecx", // 0x952a97
    "mov ecx, dword ptr [esi]", // 0x952a9a
    "mov eax, dword ptr [ebp + 8]", // 0x952a9c
    "not ecx", // 0x952a9f
    "mov edx, dword ptr [eax + 8]", // 0x952aa1
    "shr ecx, 3", // 0x952aa4
    "and ecx, edi", // 0x952aa7
    "and edx, 0xfffffffd", // 0x952aa9
    "or ecx, edx", // 0x952aac
    "mov dword ptr [eax + 8], ecx", // 0x952aae
    "mov ecx, dword ptr [esi]", // 0x952ab1
    "mov eax, dword ptr [ebp + 8]", // 0x952ab3
    "not ecx", // 0x952ab6
    "mov edx, dword ptr [eax + 8]", // 0x952ab8
    "shr ecx, 5", // 0x952abb
    "and ecx, ebx", // 0x952abe
    "and edx, 0xfffffffe", // 0x952ac0
    "or ecx, edx", // 0x952ac3
    "mov dword ptr [eax + 8], ecx", // 0x952ac5
    "call .Lm_952ec5", // 0x952ac8
    "test bl, al", // 0x952acd
    "je .Lm_952ad8", // 0x952acf
    "mov ecx, dword ptr [ebp + 8]", // 0x952ad1
    "or dword ptr [ecx + 0xc], 0x10", // 0x952ad4
    ".Lm_952ad8:",
    "test al, 4", // 0x952ad8
    "je .Lm_952ae3", // 0x952ada
    "mov ecx, dword ptr [ebp + 8]", // 0x952adc
    "or dword ptr [ecx + 0xc], 8", // 0x952adf
    ".Lm_952ae3:",
    "test al, 8", // 0x952ae3
    "je .Lm_952aee", // 0x952ae5
    "mov ecx, dword ptr [ebp + 8]", // 0x952ae7
    "or dword ptr [ecx + 0xc], 4", // 0x952aea
    ".Lm_952aee:",
    "test al, 0x10", // 0x952aee
    "je .Lm_952af8", // 0x952af0
    "mov ecx, dword ptr [ebp + 8]", // 0x952af2
    "or dword ptr [ecx + 0xc], edi", // 0x952af5
    ".Lm_952af8:",
    "test al, 0x20", // 0x952af8
    "je .Lm_952b02", // 0x952afa
    "mov eax, dword ptr [ebp + 8]", // 0x952afc
    "or dword ptr [eax + 0xc], ebx", // 0x952aff
    ".Lm_952b02:",
    "mov eax, dword ptr [esi]", // 0x952b02
    "mov ecx, 0xc00", // 0x952b04
    "and eax, ecx", // 0x952b09
    "je .Lm_952b41", // 0x952b0b
    "cmp eax, 0x400", // 0x952b0d
    "je .Lm_952b33", // 0x952b12
    "cmp eax, 0x800", // 0x952b14
    "je .Lm_952b27", // 0x952b19
    "cmp eax, ecx", // 0x952b1b
    "jne .Lm_952b47", // 0x952b1d
    "mov eax, dword ptr [ebp + 8]", // 0x952b1f
    "or dword ptr [eax], 3", // 0x952b22
    "jmp .Lm_952b47", // 0x952b25
    ".Lm_952b27:",
    "mov eax, dword ptr [ebp + 8]", // 0x952b27
    "mov ecx, dword ptr [eax]", // 0x952b2a
    "and ecx, 0xfffffffe", // 0x952b2c
    "or ecx, edi", // 0x952b2f
    "jmp .Lm_952b3d", // 0x952b31
    ".Lm_952b33:",
    "mov eax, dword ptr [ebp + 8]", // 0x952b33
    "mov ecx, dword ptr [eax]", // 0x952b36
    "and ecx, 0xfffffffd", // 0x952b38
    "or ecx, ebx", // 0x952b3b
    ".Lm_952b3d:",
    "mov dword ptr [eax], ecx", // 0x952b3d
    "jmp .Lm_952b47", // 0x952b3f
    ".Lm_952b41:",
    "mov eax, dword ptr [ebp + 8]", // 0x952b41
    "and dword ptr [eax], 0xfffffffc", // 0x952b44
    ".Lm_952b47:",
    "mov eax, dword ptr [esi]", // 0x952b47
    "mov ecx, 0x300", // 0x952b49
    "and eax, ecx", // 0x952b4e
    "je .Lm_952b72", // 0x952b50
    "cmp eax, 0x200", // 0x952b52
    "je .Lm_952b65", // 0x952b57
    "cmp eax, ecx", // 0x952b59
    "jne .Lm_952b7f", // 0x952b5b
    "mov eax, dword ptr [ebp + 8]", // 0x952b5d
    "and dword ptr [eax], 0xffffffe3", // 0x952b60
    "jmp .Lm_952b7f", // 0x952b63
    ".Lm_952b65:",
    "mov eax, dword ptr [ebp + 8]", // 0x952b65
    "mov ecx, dword ptr [eax]", // 0x952b68
    "and ecx, 0xffffffe7", // 0x952b6a
    "or ecx, 4", // 0x952b6d
    "jmp .Lm_952b7d", // 0x952b70
    ".Lm_952b72:",
    "mov eax, dword ptr [ebp + 8]", // 0x952b72
    "mov ecx, dword ptr [eax]", // 0x952b75
    "and ecx, 0xffffffeb", // 0x952b77
    "or ecx, 8", // 0x952b7a
    ".Lm_952b7d:",
    "mov dword ptr [eax], ecx", // 0x952b7d
    ".Lm_952b7f:",
    "mov eax, dword ptr [ebp + 8]", // 0x952b7f
    "mov ecx, dword ptr [ebp + 0x14]", // 0x952b82
    "and ecx, 0xfff", // 0x952b85
    "mov edx, dword ptr [eax]", // 0x952b8b
    "shl ecx, 5", // 0x952b8d
    "and edx, 0xfffe001f", // 0x952b90
    "or ecx, edx", // 0x952b96
    "mov dword ptr [eax], ecx", // 0x952b98
    "mov eax, dword ptr [ebp + 8]", // 0x952b9a
    "or dword ptr [eax + 0x20], ebx", // 0x952b9d
    "mov eax, dword ptr [ebp + 8]", // 0x952ba0
    "mov ecx, dword ptr [eax + 0x20]", // 0x952ba3
    "and ecx, 0xffffffe3", // 0x952ba6
    "or ecx, edi", // 0x952ba9
    "mov dword ptr [eax + 0x20], ecx", // 0x952bab
    "mov eax, dword ptr [ebp + 0x18]", // 0x952bae
    "fld qword ptr [eax]", // 0x952bb1
    "mov eax, dword ptr [ebp + 8]", // 0x952bb3
    "fstp qword ptr [eax + 0x10]", // 0x952bb6
    "mov eax, dword ptr [ebp + 8]", // 0x952bb9
    "or dword ptr [eax + 0x50], ebx", // 0x952bbc
    "mov eax, dword ptr [ebp + 8]", // 0x952bbf
    "mov ecx, dword ptr [eax + 0x50]", // 0x952bc2
    "and ecx, 0xffffffe3", // 0x952bc5
    "or ecx, edi", // 0x952bc8
    "mov edi, dword ptr [ebp + 0x1c]", // 0x952bca
    "mov dword ptr [eax + 0x50], ecx", // 0x952bcd
    "mov eax, dword ptr [ebp + 8]", // 0x952bd0
    "fld qword ptr [edi]", // 0x952bd3
    "fstp qword ptr [eax + 0x40]", // 0x952bd5
    "call .Lm_952ed3", // 0x952bd8
    "lea eax, [ebp + 8]", // 0x952bdd
    "push eax", // 0x952be0
    "push ebx", // 0x952be1
    "push 0", // 0x952be2
    "push dword ptr [ebp + 0x10]", // 0x952be4
    "call dword ptr [0x967130]", // 0x952be7
    "mov eax, dword ptr [ebp + 8]", // 0x952bed
    "test byte ptr [eax + 8], 0x10", // 0x952bf0
    "je .Lm_952bf9", // 0x952bf4
    "and dword ptr [esi], 0xfffffffe", // 0x952bf6
    ".Lm_952bf9:",
    "test byte ptr [eax + 8], 8", // 0x952bf9
    "je .Lm_952c02", // 0x952bfd
    "and dword ptr [esi], 0xfffffffb", // 0x952bff
    ".Lm_952c02:",
    "test byte ptr [eax + 8], 4", // 0x952c02
    "je .Lm_952c0b", // 0x952c06
    "and dword ptr [esi], 0xfffffff7", // 0x952c08
    ".Lm_952c0b:",
    "test byte ptr [eax + 8], 2", // 0x952c0b
    "je .Lm_952c14", // 0x952c0f
    "and dword ptr [esi], 0xffffffef", // 0x952c11
    ".Lm_952c14:",
    "test byte ptr [eax + 8], bl", // 0x952c14
    "je .Lm_952c1c", // 0x952c17
    "and dword ptr [esi], 0xffffffdf", // 0x952c19
    ".Lm_952c1c:",
    "mov ecx, dword ptr [eax]", // 0x952c1c
    "mov edx, 0xfffff3ff", // 0x952c1e
    "and ecx, 3", // 0x952c23
    "sub ecx, 0", // 0x952c26
    "je .Lm_952c50", // 0x952c29
    "dec ecx", // 0x952c2b
    "je .Lm_952c44", // 0x952c2c
    "dec ecx", // 0x952c2e
    "je .Lm_952c3a", // 0x952c2f
    "dec ecx", // 0x952c31
    "jne .Lm_952c52", // 0x952c32
    "or byte ptr [esi + 1], 0xc", // 0x952c34
    "jmp .Lm_952c52", // 0x952c38
    ".Lm_952c3a:",
    "mov ecx, dword ptr [esi]", // 0x952c3a
    "and ch, 0xfb", // 0x952c3c
    "or ch, 8", // 0x952c3f
    "jmp .Lm_952c4c", // 0x952c42
    ".Lm_952c44:",
    "mov ecx, dword ptr [esi]", // 0x952c44
    "and ch, 0xf7", // 0x952c46
    "or ch, 4", // 0x952c49
    ".Lm_952c4c:",
    "mov dword ptr [esi], ecx", // 0x952c4c
    "jmp .Lm_952c52", // 0x952c4e
    ".Lm_952c50:",
    "and dword ptr [esi], edx", // 0x952c50
    ".Lm_952c52:",
    "mov ecx, dword ptr [eax]", // 0x952c52
    "shr ecx, 2", // 0x952c54
    "and ecx, 7", // 0x952c57
    "sub ecx, 0", // 0x952c5a
    "je .Lm_952c72", // 0x952c5d
    "dec ecx", // 0x952c5f
    "je .Lm_952c69", // 0x952c60
    "dec ecx", // 0x952c62
    "jne .Lm_952c7b", // 0x952c63
    "and dword ptr [esi], edx", // 0x952c65
    "jmp .Lm_952c7b", // 0x952c67
    ".Lm_952c69:",
    "mov ecx, dword ptr [esi]", // 0x952c69
    "and ecx, edx", // 0x952c6b
    "or ch, 2", // 0x952c6d
    "jmp .Lm_952c79", // 0x952c70
    ".Lm_952c72:",
    "mov ecx, dword ptr [esi]", // 0x952c72
    "and ecx, edx", // 0x952c74
    "or ch, 3", // 0x952c76
    ".Lm_952c79:",
    "mov dword ptr [esi], ecx", // 0x952c79
    ".Lm_952c7b:",
    "fld qword ptr [eax + 0x40]", // 0x952c7b
    "fstp qword ptr [edi]", // 0x952c7e
    "pop edi", // 0x952c80
    "pop esi", // 0x952c81
    "pop ebx", // 0x952c82
    "pop ebp", // 0x952c83
    "ret", // 0x952c84
    ".globl _vc6m_952c85",
    "_vc6m_952c85:",
    ".Lm_952c85:",
    "push ebp", // 0x952c85
    "mov ebp, esp", // 0x952c86
    "sub esp, 0xc", // 0x952c88
    "mov eax, dword ptr [ebp + 8]", // 0x952c8b
    "push ebx", // 0x952c8e
    "push edi", // 0x952c8f
    "mov edi, eax", // 0x952c90
    "and edi, 0x1f", // 0x952c92
    "push 1", // 0x952c95
    "test al, 8", // 0x952c97
    "pop ebx", // 0x952c99
    "je .Lm_952cb0", // 0x952c9a
    "test byte ptr [ebp + 0x10], bl", // 0x952c9c
    "je .Lm_952cb0", // 0x952c9f
    "push ebx", // 0x952ca1
    "call .Lm_952f05", // 0x952ca2
    "pop ecx", // 0x952ca7
    "and edi, 0xfffffff7", // 0x952ca8
    "jmp .Lm_952e7a", // 0x952cab
    ".Lm_952cb0:",
    "test al, 4", // 0x952cb0
    "je .Lm_952cca", // 0x952cb2
    "test byte ptr [ebp + 0x10], 4", // 0x952cb4
    "je .Lm_952cca", // 0x952cb8
    "push 4", // 0x952cba
    "call .Lm_952f05", // 0x952cbc
    "pop ecx", // 0x952cc1
    "and edi, 0xfffffffb", // 0x952cc2
    "jmp .Lm_952e7a", // 0x952cc5
    ".Lm_952cca:",
    "test bl, al", // 0x952cca
    "je .Lm_952da4", // 0x952ccc
    "test byte ptr [ebp + 0x10], 8", // 0x952cd2
    "je .Lm_952da4", // 0x952cd6
    "push 8", // 0x952cdc
    "call .Lm_952f05", // 0x952cde
    "pop ecx", // 0x952ce3
    "mov eax, 0xc00", // 0x952ce4
    "mov ecx, dword ptr [ebp + 0x10]", // 0x952ce9
    "and ecx, eax", // 0x952cec
    "je .Lm_952d7c", // 0x952cee
    "cmp ecx, 0x400", // 0x952cf4
    "je .Lm_952d54", // 0x952cfa
    "cmp ecx, 0x800", // 0x952cfc
    "je .Lm_952d2c", // 0x952d02
    "cmp ecx, eax", // 0x952d04
    "jne .Lm_952d9c", // 0x952d06
    "mov ecx, dword ptr [ebp + 0xc]", // 0x952d0c
    "fld qword ptr [ecx]", // 0x952d0f
    "fcomp qword ptr [0x9689a0]", // 0x952d11
    "fld qword ptr [0xad9810]", // 0x952d17
    "fnstsw ax", // 0x952d1d
    "sahf", // 0x952d1f
    "ja .Lm_952d24", // 0x952d20
    "fchs", // 0x952d22
    ".Lm_952d24:",
    "fstp qword ptr [ebp - 0xc]", // 0x952d24
    "fld qword ptr [ebp - 0xc]", // 0x952d27
    "jmp .Lm_952d9a", // 0x952d2a
    ".Lm_952d2c:",
    "mov ecx, dword ptr [ebp + 0xc]", // 0x952d2c
    "fld qword ptr [ecx]", // 0x952d2f
    "fcomp qword ptr [0x9689a0]", // 0x952d31
    "fnstsw ax", // 0x952d37
    "sahf", // 0x952d39
    "jbe .Lm_952d44", // 0x952d3a
    "fld qword ptr [0xad9800]", // 0x952d3c
    "jmp .Lm_952d4c", // 0x952d42
    ".Lm_952d44:",
    "fld qword ptr [0xad9810]", // 0x952d44
    "fchs", // 0x952d4a
    ".Lm_952d4c:",
    "fstp qword ptr [ebp - 0xc]", // 0x952d4c
    "fld qword ptr [ebp - 0xc]", // 0x952d4f
    "jmp .Lm_952d9a", // 0x952d52
    ".Lm_952d54:",
    "mov ecx, dword ptr [ebp + 0xc]", // 0x952d54
    "fld qword ptr [ecx]", // 0x952d57
    "fcomp qword ptr [0x9689a0]", // 0x952d59
    "fnstsw ax", // 0x952d5f
    "sahf", // 0x952d61
    "jbe .Lm_952d6c", // 0x952d62
    "fld qword ptr [0xad9810]", // 0x952d64
    "jmp .Lm_952d74", // 0x952d6a
    ".Lm_952d6c:",
    "fld qword ptr [0xad9800]", // 0x952d6c
    "fchs", // 0x952d72
    ".Lm_952d74:",
    "fstp qword ptr [ebp - 0xc]", // 0x952d74
    "fld qword ptr [ebp - 0xc]", // 0x952d77
    "jmp .Lm_952d9a", // 0x952d7a
    ".Lm_952d7c:",
    "mov ecx, dword ptr [ebp + 0xc]", // 0x952d7c
    "fld qword ptr [ecx]", // 0x952d7f
    "fcomp qword ptr [0x9689a0]", // 0x952d81
    "fld qword ptr [0xad9800]", // 0x952d87
    "fnstsw ax", // 0x952d8d
    "sahf", // 0x952d8f
    "ja .Lm_952d94", // 0x952d90
    "fchs", // 0x952d92
    ".Lm_952d94:",
    "fstp qword ptr [ebp - 0xc]", // 0x952d94
    "fld qword ptr [ebp - 0xc]", // 0x952d97
    ".Lm_952d9a:",
    "fstp qword ptr [ecx]", // 0x952d9a
    ".Lm_952d9c:",
    "and edi, 0xfffffffe", // 0x952d9c
    "jmp .Lm_952e7a", // 0x952d9f
    ".Lm_952da4:",
    "test al, 2", // 0x952da4
    "je .Lm_952e7a", // 0x952da6
    "test byte ptr [ebp + 0x10], 0x10", // 0x952dac
    "je .Lm_952e7a", // 0x952db0
    "push esi", // 0x952db6
    "xor esi, esi", // 0x952db7
    "test al, 0x10", // 0x952db9
    "je .Lm_952dbf", // 0x952dbb
    "mov esi, ebx", // 0x952dbd
    ".Lm_952dbf:",
    "mov eax, dword ptr [ebp + 0xc]", // 0x952dbf
    "fld qword ptr [eax]", // 0x952dc2
    "fstp qword ptr [ebp - 0xc]", // 0x952dc4
    "fld qword ptr [ebp - 0xc]", // 0x952dc7
    "fcomp qword ptr [0x9689a0]", // 0x952dca
    "fnstsw ax", // 0x952dd0
    "sahf", // 0x952dd2
    "je .Lm_952e68", // 0x952dd3
    "fld qword ptr [ebp - 0xc]", // 0x952dd9
    "lea eax, [ebp - 4]", // 0x952ddc
    "push eax", // 0x952ddf
    "push ecx", // 0x952de0
    "push ecx", // 0x952de1
    "fstp qword ptr [esp]", // 0x952de2
    "call .Lm_95101e", // 0x952de5
    "mov eax, dword ptr [ebp - 4]", // 0x952dea
    "add esp, 0xc", // 0x952ded
    "fstp qword ptr [ebp - 0xc]", // 0x952df0
    "lea ecx, [eax - 0x600]", // 0x952df3
    "cmp ecx, 0xfffffbce", // 0x952df9
    "jge .Lm_952e0a", // 0x952dff
    "fldz", // 0x952e01
    "mov esi, ebx", // 0x952e03
    "fstp qword ptr [ebp - 0xc]", // 0x952e05
    "jmp .Lm_952e5e", // 0x952e08
    ".Lm_952e0a:",
    "fld qword ptr [ebp - 0xc]", // 0x952e0a
    "fcomp qword ptr [0x9689a0]", // 0x952e0d
    "fnstsw ax", // 0x952e13
    "sahf", // 0x952e15
    "jae .Lm_952e1c", // 0x952e16
    "mov edx, ebx", // 0x952e18
    "jmp .Lm_952e1e", // 0x952e1a
    ".Lm_952e1c:",
    "xor edx, edx", // 0x952e1c
    ".Lm_952e1e:",
    "mov al, byte ptr [ebp - 6]", // 0x952e1e
    "and eax, 0xf", // 0x952e21
    "or al, 0x10", // 0x952e24
    "mov word ptr [ebp - 6], ax", // 0x952e26
    "mov eax, 0xfffffc03", // 0x952e2a
    "cmp ecx, eax", // 0x952e2f
    "jge .Lm_952e52", // 0x952e31
    "sub eax, ecx", // 0x952e33
    ".Lm_952e35:",
    "test byte ptr [ebp - 0xc], bl", // 0x952e35
    "je .Lm_952e40", // 0x952e38
    "test esi, esi", // 0x952e3a
    "jne .Lm_952e40", // 0x952e3c
    "mov esi, ebx", // 0x952e3e
    ".Lm_952e40:",
    "shr dword ptr [ebp - 0xc], 1", // 0x952e40
    "test byte ptr [ebp - 8], bl", // 0x952e43
    "je .Lm_952e4c", // 0x952e46
    "or byte ptr [ebp - 9], 0x80", // 0x952e48
    ".Lm_952e4c:",
    "shr dword ptr [ebp - 8], 1", // 0x952e4c
    "dec eax", // 0x952e4f
    "jne .Lm_952e35", // 0x952e50
    ".Lm_952e52:",
    "test edx, edx", // 0x952e52
    "je .Lm_952e5e", // 0x952e54
    "fld qword ptr [ebp - 0xc]", // 0x952e56
    "fchs", // 0x952e59
    "fstp qword ptr [ebp - 0xc]", // 0x952e5b
    ".Lm_952e5e:",
    "fld qword ptr [ebp - 0xc]", // 0x952e5e
    "mov eax, dword ptr [ebp + 0xc]", // 0x952e61
    "fstp qword ptr [eax]", // 0x952e64
    "jmp .Lm_952e6a", // 0x952e66
    ".Lm_952e68:",
    "mov esi, ebx", // 0x952e68
    ".Lm_952e6a:",
    "test esi, esi", // 0x952e6a
    "pop esi", // 0x952e6c
    "je .Lm_952e77", // 0x952e6d
    "push 0x10", // 0x952e6f
    "call .Lm_952f05", // 0x952e71
    "pop ecx", // 0x952e76
    ".Lm_952e77:",
    "and edi, 0xfffffffd", // 0x952e77
    ".Lm_952e7a:",
    "test byte ptr [ebp + 8], 0x10", // 0x952e7a
    "je .Lm_952e91", // 0x952e7e
    "test byte ptr [ebp + 0x10], 0x20", // 0x952e80
    "je .Lm_952e91", // 0x952e84
    "push 0x20", // 0x952e86
    "call .Lm_952f05", // 0x952e88
    "pop ecx", // 0x952e8d
    "and edi, 0xffffffef", // 0x952e8e
    ".Lm_952e91:",
    "xor eax, eax", // 0x952e91
    "test edi, edi", // 0x952e93
    "pop edi", // 0x952e95
    "pop ebx", // 0x952e96
    "sete al", // 0x952e97
    "leave", // 0x952e9a
    "ret", // 0x952e9b
    ".globl _vc6m_952e9c",
    "_vc6m_952e9c:",
    ".Lm_952e9c:",
    "mov eax, dword ptr [esp + 4]", // 0x952e9c
    "cmp eax, 1", // 0x952ea0
    "je .Lm_952eb7", // 0x952ea3
    "jle .Lm_952ec1", // 0x952ea5
    "cmp eax, 3", // 0x952ea7
    "jg .Lm_952ec1", // 0x952eaa
    "mov dword ptr [0xde2f8c], 0x22", // 0x952eac
    "ret", // 0x952eb6
    ".Lm_952eb7:",
    "mov dword ptr [0xde2f8c], 0x21", // 0x952eb7
    ".Lm_952ec1:",
    "ret", // 0x952ec1
    ".globl _vc6m_952ec2",
    "_vc6m_952ec2:",
    ".Lm_952ec2:",
    "xor eax, eax", // 0x952ec2
    "ret", // 0x952ec4
    ".globl _vc6m_952ec5",
    "_vc6m_952ec5:",
    ".Lm_952ec5:",
    "push ebp", // 0x952ec5
    "mov ebp, esp", // 0x952ec6
    "push ecx", // 0x952ec8
    "wait", // 0x952ec9
    "fnstsw word ptr [ebp - 2]", // 0x952eca
    "movsx eax, word ptr [ebp - 2]", // 0x952ecd
    "leave", // 0x952ed1
    "ret", // 0x952ed2
    ".globl _vc6m_952ed3",
    "_vc6m_952ed3:",
    ".Lm_952ed3:",
    "push ebp", // 0x952ed3
    "mov ebp, esp", // 0x952ed4
    "push ecx", // 0x952ed6
    "fnstsw word ptr [ebp - 2]", // 0x952ed7
    "fnclex", // 0x952eda
    "movsx eax, word ptr [ebp - 2]", // 0x952edc
    "leave", // 0x952ee0
    "ret", // 0x952ee1
    ".globl _vc6m_952ee2",
    "_vc6m_952ee2:",
    ".Lm_952ee2:",
    "push ebp", // 0x952ee2
    "mov ebp, esp", // 0x952ee3
    "push ecx", // 0x952ee5
    "wait", // 0x952ee6
    "fnstcw word ptr [ebp - 4]", // 0x952ee7
    "mov eax, dword ptr [ebp + 0xc]", // 0x952eea
    "mov ecx, eax", // 0x952eed
    "and eax, dword ptr [ebp + 8]", // 0x952eef
    "not ecx", // 0x952ef2
    "and ecx, dword ptr [ebp - 4]", // 0x952ef4
    "or ecx, eax", // 0x952ef7
    "mov dword ptr [ebp + 0xc], ecx", // 0x952ef9
    "fldcw word ptr [ebp + 0xc]", // 0x952efc
    "movsx eax, word ptr [ebp - 4]", // 0x952eff
    "leave", // 0x952f03
    "ret", // 0x952f04
    ".globl _vc6m_952f05",
    "_vc6m_952f05:",
    ".Lm_952f05:",
    "push ebp", // 0x952f05
    "mov ebp, esp", // 0x952f06
    "push ecx", // 0x952f08
    "push ecx", // 0x952f09
    "mov cl, byte ptr [ebp + 8]", // 0x952f0a
    "test cl, 1", // 0x952f0d
    "je .Lm_952f1c", // 0x952f10
    "fld tbyte ptr [0xad997c]", // 0x952f12
    "fistp dword ptr [ebp + 8]", // 0x952f18
    "wait", // 0x952f1b
    ".Lm_952f1c:",
    "test cl, 8", // 0x952f1c
    "je .Lm_952f31", // 0x952f1f
    "wait", // 0x952f21
    "fnstsw ax", // 0x952f22
    "fld tbyte ptr [0xad997c]", // 0x952f24
    "fstp qword ptr [ebp - 8]", // 0x952f2a
    "wait", // 0x952f2d
    "wait", // 0x952f2e
    "fnstsw ax", // 0x952f2f
    ".Lm_952f31:",
    "test cl, 0x10", // 0x952f31
    "je .Lm_952f40", // 0x952f34
    "fld tbyte ptr [0xad9988]", // 0x952f36
    "fstp qword ptr [ebp - 8]", // 0x952f3c
    "wait", // 0x952f3f
    ".Lm_952f40:",
    "test cl, 4", // 0x952f40
    "je .Lm_952f4e", // 0x952f43
    "fldz", // 0x952f45
    "fld1", // 0x952f47
    "fdivrp st(1)", // 0x952f49
    "fstp st(0)", // 0x952f4b
    "wait", // 0x952f4d
    ".Lm_952f4e:",
    "test cl, 0x20", // 0x952f4e
    "je .Lm_952f59", // 0x952f51
    "fldpi", // 0x952f53
    "fstp qword ptr [ebp - 8]", // 0x952f55
    "wait", // 0x952f58
    ".Lm_952f59:",
    "leave", // 0x952f59
    "ret", // 0x952f5a
    ".section .data",
    ".text",
);

extern "C" {
    fn vc6m_945640();
    fn vc6m_945ff0();
    fn vc6m_946012();
    fn vc6m_9461e5();
    fn vc6m_94bb70();
    fn vc6m_94bb87();
    fn vc6m_94bbd0();
    fn vc6m_94bbe5();
    fn vc6m_94bc15();
    fn vc6m_94bc6e();
    fn vc6m_94bcb9();
    fn vc6m_94bd5c();
    fn vc6m_94be8c();
    fn vc6m_950ecb();
    fn vc6m_950f9b();
    fn vc6m_950fc4();
    fn vc6m_95101e();
    fn vc6m_9510df();
    fn vc6m_9510f1();
    fn vc6m_9529d2();
    fn vc6m_952c85();
    fn vc6m_952e9c();
    fn vc6m_952ec2();
    fn vc6m_952ec5();
    fn vc6m_952ed3();
    fn vc6m_952ee2();
    fn vc6m_952f05();
}

/// The transcription of the routine at `address` (for the self-test against the original).
pub(crate) fn entry(address: usize) -> usize {
    routines().into_iter().find(|&(a, _)| a == address).map(|(_, f)| f).unwrap_or(0)
}

/// The transcribed routines, at their original addresses (standalone exe).
pub(crate) fn routines() -> Vec<(usize, usize)> {
    vec![(0x945640, vc6m_945640 as *const () as usize), (0x945ff0, vc6m_945ff0 as *const () as usize), (0x946012, vc6m_946012 as *const () as usize), (0x9461e5, vc6m_9461e5 as *const () as usize), (0x94bb70, vc6m_94bb70 as *const () as usize), (0x94bb87, vc6m_94bb87 as *const () as usize), (0x94bbd0, vc6m_94bbd0 as *const () as usize), (0x94bbe5, vc6m_94bbe5 as *const () as usize), (0x94bc15, vc6m_94bc15 as *const () as usize), (0x94bc6e, vc6m_94bc6e as *const () as usize), (0x94bcb9, vc6m_94bcb9 as *const () as usize), (0x94bd5c, vc6m_94bd5c as *const () as usize), (0x94be8c, vc6m_94be8c as *const () as usize), (0x950ecb, vc6m_950ecb as *const () as usize), (0x950f9b, vc6m_950f9b as *const () as usize), (0x950fc4, vc6m_950fc4 as *const () as usize), (0x95101e, vc6m_95101e as *const () as usize), (0x9510df, vc6m_9510df as *const () as usize), (0x9510f1, vc6m_9510f1 as *const () as usize), (0x9529d2, vc6m_9529d2 as *const () as usize), (0x952c85, vc6m_952c85 as *const () as usize), (0x952e9c, vc6m_952e9c as *const () as usize), (0x952ec2, vc6m_952ec2 as *const () as usize), (0x952ec5, vc6m_952ec5 as *const () as usize), (0x952ed3, vc6m_952ed3 as *const () as usize), (0x952ee2, vc6m_952ee2 as *const () as usize), (0x952f05, vc6m_952f05 as *const () as usize)]
}
