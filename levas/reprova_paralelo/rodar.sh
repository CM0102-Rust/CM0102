#!/bin/bash
# reprova das mutacoes das bancadas (28/11/2026): uso rodar.sh BANCADA LEVA [LISTA]
K=$1; N=$2; L=${3:-_reprova_$N}; R=/d/Sistemas/CM0102
export PYTHONIOENCODING=utf-8 CM_TEXTOS=1 CM_VAGAS=5
FIM=2002-06-01; [ -f $R/levas/$N/ATE ] && FIM=$(head -1 $R/levas/$N/ATE | tr -d '\r')
M=(); [ -f $R/levas/$N/LIGAS ] && M=(--ligas "$(head -1 $R/levas/$N/LIGAS | tr -d '\r')" --limite 3600)
OUT=$R/levas/reprova_paralelo/leva$N.txt; [ -n "$3" ] && OUT=$R/levas/reprova_paralelo/$L.txt
cd $R/copias/bancada$K/engenharia-reversa
python -u mutacoes.py mutacoes/$L.py --carreira $FIM --confirmar 2001-08-20 --confirmar-pt "${M[@]}" > $OUT 2>&1
echo "=== FIM $?" >> $OUT
