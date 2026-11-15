

# list directories
DIRS=$(ls -d */)

# echo $DIRS


for i in $DIRS
do
    # echo $i
    cd $i
    echo "[CLEAN] cleaning directory $i"
    cargo clean
    cd ../
done