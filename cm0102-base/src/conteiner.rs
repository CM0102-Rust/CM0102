//! O contêiner do jogo (`si/code/zipdir.cpp`): o formato dos `.sav` e `.qst`. Rotinas da 158ª leva
//! (o save acima de 2 GB). Este arquivo é usado por duas DLLs: a `ddraw.dll` do projeto (`rust/`) e a
//! DLL só do save (`save/`, para os exes do NickPatcher), por isso não depende de nada do motor:
//! só de `crate::ganchos::ramo` e `crate::registro::linha` (ambos do `cm0102-base`).

use core::ffi::c_void;

#[link(name = "kernel32")]
extern "system" {
    fn SetFilePointer(h: *mut c_void, baixo: i32, alto: *mut i32, metodo: u32) -> u32;
    fn GetLastError() -> u32;
}

/// A caixa de erro do jogo para o arquivo e a linha (a mesma de `motor::aviso_em`).
unsafe fn aviso_em(arquivo: u32, linha: u32) {
    let formatar: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(0x944c9fu32 as usize);
    let separar: unsafe extern "C" fn(u32, u32, u32, *mut u8, *mut u8) = core::mem::transmute(0x944cffu32 as usize);
    let juntar: unsafe extern "C" fn(*mut u8, *mut u8, u32) -> u32 = core::mem::transmute(0x90d130u32 as usize);
    let caixa: unsafe extern "C" fn(u32, u32, u32) = core::mem::transmute(0x5e8290u32 as usize);
    let (mut nome, mut ext) = ([0u8; 256], [0u8; 256]);
    separar(arquivo, 0, 0, nome.as_mut_ptr(), ext.as_mut_ptr());
    let s = juntar(nome.as_mut_ptr(), ext.as_mut_ptr(), linha);
    formatar(0xae24d0, 0x9870e8, s, nome.as_ptr(), ext.as_ptr(), linha); // "v%s %s.%s %d"
    caixa(0x9870e0, 0xae24d0, 0);
    *(0xb67a34 as *mut u32) = 0;
}

/// O `fseek(f, pos, SEEK_SET)` da CRT do jogo (0x946a22) com a posicao em 64 bits: as mesmas marcas
/// no `FILE` (tira o fim de arquivo, esvazia o buffer pela 0x94af9e, acerta leitura/escrita e o
/// tamanho do buffer) e o `_lseek` (0x94c552) por `SetFilePointer` com a parte alta, limpando o
/// fim de arquivo na tabela de arquivos ([0xde42e0], 8 bytes por arquivo). 0 ou -1, como a original.
unsafe fn buscar_64(f: u32, pos: u64) -> i32 {
    buscar_64_de(f, pos, 0)
}

/// O mesmo a partir do começo (`metodo` 0) ou do fim (2) do arquivo.
unsafe fn buscar_64_de(f: u32, pos: u64, metodo: u32) -> i32 {
    let esvaziar: unsafe extern "C" fn(u32) -> i32 = core::mem::transmute(0x94af9eu32 as usize);
    let manejador: unsafe extern "C" fn(i32) -> i32 = core::mem::transmute(0x94fdedu32 as usize);
    let marcas = (f + 0xc) as *mut u32;
    if *marcas & 0x83 == 0 {
        *(0xde2f8c as *mut u32) = 0x16;
        return -1;
    }
    *marcas &= !0x10;
    esvaziar(f);
    if *marcas & 0x80 != 0 {
        *marcas &= !3;
    } else if *marcas & 1 != 0 && *marcas & 8 != 0 && *marcas & 0x400 == 0 {
        *((f + 0x18) as *mut u32) = 0x200;
    }
    let fd = *((f + 0x10) as *const i32);
    if fd < 0 || fd as u32 >= *(0xde43e0 as *const u32) {
        *(0xde2f8c as *mut u32) = 9;
        return -1;
    }
    let info = *((0xde42e0 + 4 * (fd as u32 >> 5)) as *const u32) + 8 * (fd as u32 & 0x1f);
    let h = manejador(fd);
    if h == -1 {
        *(0xde2f8c as *mut u32) = 9;
        return -1;
    }
    let mut alto = (pos >> 32) as i32;
    let baixo = SetFilePointer(h as *mut c_void, pos as u32 as i32, &mut alto, metodo);
    if baixo == u32::MAX && GetLastError() != 0 {
        return -1;
    }
    *((info + 4) as *mut u8) &= !2;
    0
}

/// O `ftell` da CRT do jogo (0x946aae) em 64 bits, para arquivos binários (os do contêiner): a
/// posição do `_lseek` menos o que ainda está no buffer de leitura (`_cnt`, +4) ou mais o que está
/// no de escrita (`_ptr` − `_base`, +0/+8). A original devolve -1 acima de 2 GB.
unsafe fn posicao_64(f: u32) -> u64 {
    let manejador: unsafe extern "C" fn(i32) -> i32 = core::mem::transmute(0x94fdedu32 as usize);
    let cnt = (f + 4) as *mut i32;
    if *cnt < 0 {
        *cnt = 0;
    }
    let fd = *((f + 0x10) as *const i32) as u32;
    let h = manejador(fd as i32);
    let mut alto = 0i32;
    let baixo = SetFilePointer(h as *mut c_void, 0, &mut alto, 1);
    // como o _lseek da original: limpa o fim de arquivo na tabela de arquivos
    *((*((0xde42e0 + 4 * (fd >> 5)) as *const u32) + 8 * (fd & 0x1f) + 4) as *mut u8) &= !2;
    let pos = ((alto as u32 as u64) << 32) | baixo as u64;
    let marcas = *((f + 0xc) as *const u32);
    if marcas & 1 != 0 || marcas & 0x108 == 0 {
        pos.wrapping_sub(*cnt as u64)
    } else {
        pos + (*(f as *const u32) - *((f + 8) as *const u32)) as u64
    }
}

/// Items beyond 4 GB (26/12/2026). The index has 32 bits for a position; with these on, the high half goes in the last
/// 4 bytes of the item's name field (+0x108, always 0 until now: no name has 256 letters). Only for who runs every
/// routine of zipdir.cpp in Rust (the standalone exe): the DLLs keep refusing such an item.
pub static BEYOND_4GB: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// The header's second dword of a save with items beyond 4 GB. Every earlier program looks for 0x16, so it does not list
/// the save instead of reading it wrong.
const LARGE_SAVE: u32 = 0x18;
const SAVE: u32 = 0x16;
const HIGH: u32 = 0x108;
const HEADER_BYTES: usize = 0x416ec;

/// The position of the item whose index entry is at `item`.
unsafe fn posicao_do_item(item: u32) -> u64 {
    let u = |a: u32| core::ptr::read_unaligned(a as *const u32) as u64;
    u(item) | if BEYOND_4GB.load(core::sync::atomic::Ordering::Relaxed) { u(item + HIGH) << 32 } else { 0 }
}

/// The header and index at `h` (0x416ec bytes) just read from a file, in the layout the routines use. In the file, an
/// item beyond 4 GB has 0xffffffff as position and size, which no reader takes for an item of the file, and the true
/// ones in the name's tail: low position +0x100, size +0x104, high position +0x108.
pub unsafe fn indice_lido(h: u32) {
    let (u, por) = (|a: u32| core::ptr::read_unaligned(a as *const u32), |a: u32, v: u32| core::ptr::write_unaligned(a as *mut u32, v));
    if !BEYOND_4GB.load(core::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let large = u(h + 4) == LARGE_SAVE;
    if large {
        por(h + 4, SAVE);
    }
    for i in 0..u(h + 8).min(1000) {
        let item = h + 12 + 0x10c * i;
        if !large {
            por(item + HIGH, 0); // whatever an earlier program left after the name is not a position
        } else if u(item + HIGH) != 0 {
            por(item, u(item + 0x100));
            por(item + 4, u(item + 0x104));
            por(item + 0x100, 0);
            por(item + 0x104, 0);
        }
    }
}

/// The header and index at `h` as the file keeps them (see `indice_lido`): the same bytes while no item is beyond 4 GB.
pub unsafe fn indice_a_gravar(h: u32) -> Vec<u8> {
    let mut b = core::slice::from_raw_parts(h as *const u8, HEADER_BYTES).to_vec();
    if !BEYOND_4GB.load(core::sync::atomic::Ordering::Relaxed) {
        return b;
    }
    let u = |b: &[u8], a: usize| u32::from_le_bytes([b[a], b[a + 1], b[a + 2], b[a + 3]]);
    let mut large = false;
    for i in 0..u(&b, 8).min(1000) as usize {
        let item = 12 + 0x10c * i;
        if u(&b, item + HIGH as usize) != 0 {
            large = true;
            b.copy_within(item..item + 8, item + 0x100);
            b[item..item + 8].fill(0xff);
        }
    }
    if large {
        b[4..8].copy_from_slice(&LARGE_SAVE.to_le_bytes());
    }
    b
}

/// { 0x9326e0 } (cdecl, si/code/zipdir.cpp): `zopen(caminho, nome, modo, a4, tipo)` abre o item `nome`
/// do contêiner do jogo (o formato do `.sav`, do banco e dos históricos): 12 bytes de cabeçalho em
/// +0x19 (tipo 3/4, a4, quantos; os antigos 1/2 viram 3/4 e trazem 250 itens), o índice de 1000 itens
/// de 0x10c bytes em +0x25 (posição, tamanho, nome) e os buffers de leitura (+0x41705) e escrita
/// (+0x72445). Com `modo` 1 abre para gravar ("r+b", ou cria com "w+b" e o cabeçalho), senão para ler
/// ("rb"). Lendo, acha o item e vai à posição dele; gravando, acrescenta o item no fim (no máximo 999).
/// Diferença da original, de propósito (o save acima de 2 GB): a posição do item é lida e gravada
/// como 32 bits sem sinal e o arquivo é percorrido em 64 bits; a original usa `fseek`/`ftell` com
/// sinal (acima de 2 GB a posição vira -1 ao gravar e a busca falha ao ler: `comp_stats.cpp 6000/6007`).
/// Acima de 4 GB o índice não cabe: sem `BEYOND_4GB` o item é recusado (como um contêiner cheio) e o save
/// falha sem estragar o arquivo; com ele, a parte alta da posição vai na sobra do nome.
pub unsafe extern "C" fn abrir_no_conteiner(caminho: u32, nome: *const u8, modo: u32, a4: u32, tipo: u32) -> u32 {
    let novo: unsafe extern "C" fn(u32) -> u32 = core::mem::transmute(0x944cf1u32 as usize);
    let liberar: unsafe extern "C" fn(u32) = core::mem::transmute(0x944c94u32 as usize);
    let abrir: unsafe extern "C" fn(u32, u32) -> u32 = core::mem::transmute(0x945b00u32 as usize);
    let fechar: unsafe extern "C" fn(u32) -> i32 = core::mem::transmute(0x945a09u32 as usize);
    let ler: unsafe extern "C" fn(u32, u32, u32, u32) -> u32 = core::mem::transmute(0x945bfeu32 as usize);
    let escrever: unsafe extern "C" fn(u32, u32, u32, u32) -> u32 = core::mem::transmute(0x945ce6u32 as usize);
    let formatar: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(0x944c9fu32 as usize);
    let u = |p: u32, o: u32| core::ptr::read_unaligned((p + o) as *const u32);
    let por = |p: u32, o: u32, v: u32| core::ptr::write_unaligned((p + o) as *mut u32, v);
    let item = |z: u32, i: u32| z + 0x25 + 0x10c * i as u32;
    if a4 == 0x14 {
        return 0;
    }
    let z = novo(0xa3191);
    if z == 0 {
        aviso_em(0xad6ab0, 0x52);
        return 0;
    }
    por(z, 0xa318d, 0);
    por(z, 0xa3189, 0);
    por(z, 0xa3185, 0);
    por(z, 4, modo);
    let ler_indice = |z: u32, f: u32| {
        if ler(z + 0x19, 0xc, 1, f) != 0 {
            let mut antigo = false;
            if u(z, 0x19) == 1 {
                por(z, 0x19, 3);
                antigo = true;
            }
            if u(z, 0x19) == 2 {
                por(z, 0x19, 4);
                antigo = true;
            }
            ler(z + 0x25, 0x10c, if antigo { 0xfa } else { 0x3e8 }, f);
            indice_lido(z + 0x19);
        }
    };
    let f;
    if modo == 1 {
        let g = abrir(caminho, 0x9c7848);
        por(z, 0, g as u32);
        if g == 0 {
            let g = abrir(caminho, 0xad6aac);
            por(z, 0, g as u32);
            if g == 0 {
                liberar(z);
                return 0;
            }
            por(z, 0x19, tipo);
            por(z, 0x1d, a4);
            por(z, 0x21, 0);
            crate::ganchos::ramo("conteiner criado");
            escrever(z + 0x19, 0x416ec, 1, g);
            f = g;
        } else {
            ler_indice(z, g);
            f = g;
        }
    } else {
        let g = abrir(caminho, 0x98f928);
        por(z, 0, g as u32);
        if g == 0 {
            liberar(z);
            return 0;
        }
        ler_indice(z, g);
        f = g;
    }
    let desistir = |z: u32| {
        fechar(u(z, 0) as u32);
        por(z, 0, 0);
        liberar(z);
        0u32
    };
    let t = u(z, 0x19);
    if t != 3 && t != 4 {
        return desistir(z);
    }
    // o item com esse nome
    let quantos = u(z, 0x21) as i32;
    let mut achado = None;
    let mut i = 0i32;
    while i < quantos {
        let a = core::ffi::CStr::from_ptr((item(z, i as u32) + 8) as *const core::ffi::c_char);
        if a.to_bytes() == core::ffi::CStr::from_ptr(nome as *const core::ffi::c_char).to_bytes() {
            achado = Some(i as u32);
            break;
        }
        i += 1;
    }
    por(z, 0x14, 0);
    por(z, 0x10, 0);
    if modo == 0 {
        match achado {
            Some(k) => {
                crate::ganchos::ramo("conteiner lido");
                por(z, 0xc, k);
                // a posição sem sinal: o item pode estar entre 2 e 4 GB, ou além (`BEYOND_4GB`)
                buscar_64(f, posicao_do_item(item(z, k)));
                por(z, 8, 0);
                z
            }
            None => {
                formatar(0xde1f64, 0xad6a90, nome);
                desistir(z)
            }
        }
    } else {
        if achado.is_some() {
            formatar(0xde1f64, 0xad6a70, nome);
            return desistir(z);
        }
        if quantos >= 0x3e7 {
            return desistir(z);
        }
        crate::ganchos::ramo("conteiner gravado");
        let k = quantos as u32;
        por(z, 0xc, k);
        por(z, 0x21, k + 1);
        let n = core::ffi::CStr::from_ptr(nome as *const core::ffi::c_char).to_bytes_with_nul();
        core::ptr::copy_nonoverlapping(n.as_ptr(), (item(z, k) + 8) as *mut u8, n.len());
        buscar_64_de(f, 0, 2);
        let pos = posicao_64(f);
        let longe = BEYOND_4GB.load(core::sync::atomic::Ordering::Relaxed);
        if pos > u32::MAX as u64 && (!longe || u(z, 0x1d) != SAVE) {
            // só o save do exe independente tem lugar para a parte alta
            crate::registro::linha(&format!("conteiner: item alem de 4 GB recusado ({} bytes)", pos));
            por(z, 0x21, k);
            return desistir(z);
        }
        por(item(z, k), 0, pos as u32);
        por(item(z, k), 4, 0);
        if longe {
            por(item(z, k), HIGH, (pos >> 32) as u32);
        }
        por(z, 8, 0);
        z
    }
}

/// { 0x933080 } (cdecl, zipdir.cpp): `zseek(z, desloc, origem)` no item aberto para leitura
/// (origem 0 = começo do item, 1 = posição atual, 2 = fim; outra = posição 0 do arquivo). Fora do
/// item, ou aberto para gravar, devolve -1. No tipo 4 (comprimido) volta ao começo do item e lê
/// até o ponto; no tipo 3 vai direto com `fseek`. Diferença de propósito (o save acima de 2 GB):
/// posições sem sinal e busca em 64 bits.
pub unsafe extern "C" fn buscar_no_conteiner(z: u32, desloc: i32, origem: u32) -> i32 {
    let ler: unsafe extern "C" fn(*mut u8, u32, u32, u32) -> u32 = core::mem::transmute(0x932c30u32 as usize);
    let u = |o: u32| core::ptr::read_unaligned((z + o) as *const u32);
    if z == 0 || u(4) != 0 {
        return -1;
    }
    let item = 0x25 + 0x10c * u(0xc) as u32;
    let (pos, tam) = (posicao_do_item(z + item), u(item + 4) as u64);
    let desloc = desloc as i64 as u64;
    let alvo = match origem {
        0 => pos.wrapping_add(desloc),
        1 => posicao_64(u(0) as u32).wrapping_add(desloc),
        2 => pos.wrapping_add(tam).wrapping_add(desloc),
        _ => 0,
    };
    if alvo >= pos.wrapping_add(tam) || alvo < pos {
        return -1;
    }
    core::ptr::write_unaligned((z + 8) as *mut u32, (alvo - pos) as u32);
    if u(0x19) != 4 {
        crate::ganchos::ramo("conteiner busca direta");
        return buscar_64(u(0) as u32, alvo);
    }
    crate::ganchos::ramo("conteiner busca relendo");
    buscar_64(u(0) as u32, pos);
    core::ptr::write_unaligned((z + 0x14) as *mut u32, 0);
    core::ptr::write_unaligned((z + 0x10) as *mut u32, 0);
    // como a original: relê o z+8 a cada byte lido
    let mut b = 0u8;
    let mut i = 0i32;
    while i < u(8) as i32 {
        ler(&mut b, 1, 1, z);
        i += 1;
    }
    0
}

/// { 0x933170 } (cdecl, zipdir.cpp): `ztell(z)`. No tipo 4 devolve a posição do item mais o
/// deslocamento (z+8); no tipo 3, o `ftell` menos a posição do item (em 64 bits, aqui).
pub unsafe extern "C" fn posicao_no_conteiner(z: u32) -> i32 {
    if z == 0 {
        return -1;
    }
    let u = |o: u32| core::ptr::read_unaligned((z + o) as *const u32);
    let item = 0x25 + 0x10c * u(0xc) as u32;
    crate::ganchos::ramo("conteiner posicao");
    if u(0x19) == 4 {
        return u(item).wrapping_add(u(8)) as i32;
    }
    posicao_64(u(0) as u32).wrapping_sub(posicao_do_item(z + item)) as i32
}

#[cfg(all(test, target_pointer_width = "32"))]
mod tests {
    use super::*;

    #[test]
    fn index_beyond_4gb_round_trip() {
        let mut h = vec![0u8; HEADER_BYTES];
        let put = |h: &mut [u8], a: usize, v: u32| h[a..a + 4].copy_from_slice(&v.to_le_bytes());
        let (one, two) = (12, 12 + 0x10c);
        for (a, v) in [(0, 3), (4, SAVE), (8, 2), (one, HEADER_BYTES as u32), (one + 4, 50), (two, 7), (two + 4, 9)] {
            put(&mut h, a, v);
        }
        h[one + 8..one + 13].copy_from_slice(b"a.dat");
        h[two + 8..two + 13].copy_from_slice(b"b.dat");
        unsafe {
            BEYOND_4GB.store(true, core::sync::atomic::Ordering::Relaxed);
            assert_eq!(indice_a_gravar(h.as_ptr() as u32), h, "a save below 4 GB keeps its bytes");
            put(&mut h, two + HIGH as usize, 1);
            assert_eq!(posicao_do_item(h.as_ptr() as u32 + two as u32), (1 << 32) + 7);
            let mut file = indice_a_gravar(h.as_ptr() as u32);
            assert_eq!(file[4..8], LARGE_SAVE.to_le_bytes());
            assert_eq!(file[two..two + 8], [0xff; 8]);
            indice_lido(file.as_mut_ptr() as u32);
            assert_eq!(file, h);
            let mut old = h.clone(); // the same tail in a save of the old format is leftover, not a position
            indice_lido(old.as_mut_ptr() as u32);
            assert_eq!(posicao_do_item(old.as_ptr() as u32 + two as u32), 7);
            BEYOND_4GB.store(false, core::sync::atomic::Ordering::Relaxed);
        }
    }
}
