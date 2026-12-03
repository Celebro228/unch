#!/bin/sh
cd $HOME/.local/share/unch
path=$(fzf)
exec=$(cat $path)
eval $exec
