#include "subsets.h"

int main(){
    size_t numSets = 0;
    Subset* sets = readSubsets(numSets);

    findMaxPair(sets, numSets);
    freeSubsets(sets, numSets);

    return 0;
}