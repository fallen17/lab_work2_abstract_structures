#include "subsets.h"
#include "HashSet.h"
#include <iostream>
#include <string>

using namespace std;

Subset* readSubsets(size_t& numSets){
    cout << "кол-во подмножеств ";
    if(!(cin >> numSets) || numSets == 0){
        numSets = 0;
        return nullptr;
    }

    Subset* sets = new Subset[numSets];
    for (size_t i = 0; i < numSets; ++i){
        cout << "кол-во элементов в подмножестве " << i + 1 << ": ";
        cin >> sets[i].size;

        if(sets[i].size > 0){
            sets[i].elements = new string[sets[i].size];
            cout << "элементы: ";
            for(size_t j = 0; j < sets[i].size; ++j){
                cin >> sets[i].elements[j];
            }
        } 
        else {sets[i].elements = nullptr;}
    }
    return sets;
}

void freeSubsets(Subset* sets, size_t numSets){
    if (!sets) return;
    for (size_t i = 0; i < numSets; ++i){
        delete[] sets[i].elements;
    }
    delete[] sets;
}

size_t findInter(const Subset& setA, const Subset& setB, string* commonElements){
    HashSet hashSet;
    for(size_t i = 0; i < setA.size; ++i){
        hashSet.add(setA.elements[i]);
    }

    HashSet addedElements;
    size_t count = 0;
    for(size_t i = 0; i < setB.size; ++i){
        if(hashSet.contains(setB.elements[i]) && !addedElements.contains(setB.elements[i])){
            addedElements.add(setB.elements[i]);
            commonElements[count++] = setB.elements[i];
        }
    }
    return count;
}

void printSet(const Subset& s){
    cout << "{";
    for(size_t i = 0; i < s.size; ++i){
        cout << s.elements[i] << (i + 1 < s.size ? ", " : "");
    }
    cout << "}";
}

void findMaxPair(const Subset* sets, size_t numSets){
    if(!(sets) || numSets < 2){
        cout << "нужно минимум 2 подмножества" << endl;
        return;
    }

    size_t maxSubsetSize = 0;
    for (size_t i = 0; i < numSets; ++i){
        if (sets[i].size > maxSubsetSize){
            maxSubsetSize = sets[i].size;
        }
    }

    string* currCommon = new string[maxSubsetSize];
    string* bestCommon = new string[maxSubsetSize];
    int maxCount = -1;
    size_t bestIdx1 = 0;
    size_t bestIdx2 = 1;

    for(size_t i = 0; i < numSets; ++i){
        for(size_t j = i + 1; j < numSets; ++j){
            size_t count = findInter(sets[i], sets[j], currCommon);
            if((int)count >= maxCount){
                maxCount = (int)count;
                bestIdx1 = i;
                bestIdx2 = j;
                for(size_t k = 0; k < count; ++k){
                    bestCommon[k] = currCommon[k];
                }
            }
        }
    }
    cout << "\nВывод: {";
    printSet(sets[bestIdx1]);
    cout << ", ";
    printSet(sets[bestIdx2]);
    cout << "}, количество общих элементов: " << maxCount;

    if (maxCount > 0) {
        cout << " (элемент" << (maxCount > 1 ? "ы " : " ");
        for (int i = 0; i < maxCount; ++i) {
            cout << bestCommon[i];
            if (i + 1 < maxCount) {
                cout << (i + 2 == maxCount ? " и " : ", ");
            }
        }
        cout << ")";
    }
    cout << endl;

    delete[] currCommon;
    delete[] bestCommon;
}