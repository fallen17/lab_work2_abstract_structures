#ifndef SUBSET_H
#define SUBSET_H

#include <string>
#include <cstddef>

struct Subset{
    std::string* elements;
    size_t size;
};


Subset* readSubsets(size_t& numSets);
void freeSubsets(Subset* sets, size_t numSets);
size_t findInter(const Subset& setA, const Subset& setB, std::string* commonElements);
void printSet(const Subset& s);
void findMaxPair(const Subset* sets, size_t numSets);

#endif