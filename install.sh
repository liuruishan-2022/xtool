#!/bin/sh

cargo build --release -p xtool
cp target/release/xtool /usr/local/bin/