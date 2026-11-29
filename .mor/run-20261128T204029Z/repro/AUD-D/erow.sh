#!/bin/sh
# usage: erow.sh E001 E002 ... ; prints MOR_CASE.md table rows for those ids
for id in "$@"; do grep -n "^| $id |" /Users/jemanuel/projects/franken_concrete/MOR_CASE.md; done
