# Mutacoes (fz_a_8), carreira inglesa ate 2002-06-01:
# - shared_return_zero devolve 1: a passagem de temporada do jogo (game_season_update_pass, 0x5d5ae0, ja em Rust:
#   `call [vtable+0x2c]; test eax, eax; jne` para o fim do laco) pula toda competicao que usa o padrao do slot 0x2c (as
#   ligas e copas inglesas entre elas): a carreira muda; o comparador tambem acusa, pela escolha do uniforme (kit,
#   0x6d47e0, em toda partida), desde os amistosos de julho, antes de 2001-08-20.
MUTACOES = [
    ('fz_a_8_shared_zero_um',
     '    0 // fz_a_8: the shared zero',
     '    1 // mutation',
     'fz_a_8 shared zero'),
]
