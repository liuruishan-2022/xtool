#!/bin/sh

cargo build --release -p xtool
sudo cp target/release/xtool /usr/local/bin/