#!/usr/bin/env bash

cargo build --release --quiet
cd ./target/release

for i in {1..10}; do
    out=$(
    ./day02_numeric &&
    ./day02 &&
    ./day02_optimized)
    echo "$out"

    width=$(wc -L <<< "$out")
    printf -v line '%*s' "$width" ''
    echo "${line// /-}"
done
