#!/bin/bash
# so a comparacao ate 2001-08-20 (as mutacoes cuja comparacao parou num comparador que dava alarme falso): uso rodar_jogo.sh BANCADA LISTA LEVA
K=$1; L=$2; N=$3; R=/d/Sistemas/CM0102
export PYTHONIOENCODING=utf-8 CM_TEXTOS=1 CM_VAGAS=5
M=(); [ -f $R/levas/$N/LIGAS ] && M=(--ligas "$(head -1 $R/levas/$N/LIGAS | tr -d '\r')" --limite 3600)
cd $R/copias/bancada$K/engenharia-reversa
python -u mutacoes.py mutacoes/$L.py --jogo 2001-08-20 "${M[@]}" > $R/levas/reprova_paralelo/$L.txt 2>&1
echo "=== FIM $?" >> $R/levas/reprova_paralelo/$L.txt
