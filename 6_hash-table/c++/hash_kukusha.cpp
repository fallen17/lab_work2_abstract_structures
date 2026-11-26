#include "hash_kukusha.h"
#include <iostream>
#include <string>

Node::Node(int k) : key(k), next(nullptr){}

KukuStash::KukuStash(int cap, int loopLimit) : capacity(cap), maxLoop(loopLimit)
, stashHead(nullptr){
    table1 = new int[capacity];
    table2 = new int[capacity];
    occupied1 = new bool[capacity];
    occupied2 = new bool[capacity];

    for(int i = 0; i < capacity; ++i){
        occupied1[i] = false;
        occupied2[i] = false;
    }
}

KukuStash::~KukuStash(){
    delete[] table1;
    delete[] table2;
    delete[] occupied1;
    delete[] occupied2;

    while (stashHead != nullptr){
        Node* temp = stashHead;
        stashHead = stashHead->next;
        delete temp;
    }
}

int KukuStash::hash1(int key) const{
    unsigned int val = (key < 0) ? (unsigned int)(-key) : (unsigned int)key;
    unsigned int sum = 0;

    while (val > 0) {
        sum += val % 1000;
        val /= 1000;}
    return (int)(sum % (unsigned int)capacity);
}

int KukuStash::hash2(int key) const{
    unsigned int val = (key < 0) ? (unsigned int)(-key) : (unsigned int)key;
    unsigned int sum = 0;
    int blockIndex = 0;

    while (val > 0) {
        unsigned int part = val % 1000;
        if (blockIndex % 2 == 1) {
            unsigned int d1 = part % 10;
            unsigned int d2 = (part / 10) % 10;
            unsigned int d3 = part / 100;
            part = d1 * 100 + d2 * 10 + d3;
        }
        sum += part;
        val /= 1000;
        ++blockIndex;
    }

    if (sum == 0) sum = 1;

    return (int)(sum % (unsigned int)capacity);
}

void KukuStash::insertToStash(int key){
    Node* newNode = new Node(key);
    newNode->next = stashHead;
    stashHead = newNode;
}

bool KukuStash::contains(int key) const{
    int h1 = hash1(key);
    if (occupied1[h1] && table1[h1] == key) return true;

    int h2 = hash2(key);
    if(occupied2[h2] && table2[h2] == key) return true;

    Node* curr = stashHead;
    while (curr != nullptr){
        if(curr->key == key) return true;
        curr = curr->next;
    }
    return false;
}

void KukuStash::insert(int key){
    if(contains(key)) return;

    int currentKey = key;
    int tableId = 1;

    for(int step = 0; step < maxLoop * 2; ++step){
        if (tableId == 1){
            int h1 = hash1(currentKey);
            if(!occupied1[h1]){
                table1[h1] = currentKey;
                occupied1[h1] = true;
                return;
            }
            if (table1[h1] == currentKey) {break;}

            int evicted = table1[h1];
            table1[h1] = currentKey;
            currentKey = evicted;
            tableId = 2;
        } else {
            int h2 = hash2(currentKey);
            if(!occupied2[h2]){
                table2[h2] = currentKey;
                occupied2[h2] = true;
                return;}

            if(table2[h2] == currentKey) {break;}

            int evicted = table2[h2];
            table2[h2] = currentKey;
            currentKey = evicted;
            tableId = 1;
        }
    }

    if (!contains(currentKey)){
        std::cout << "Лимит итераций исчерпан. Ключ " << currentKey << " ушел в список\n";
        insertToStash(currentKey);
    }
}

bool KukuStash::remove(int key){
    int h1 = hash1(key);
    if(occupied1[h1] && table1[h1] == key){
        occupied1[h1] = false;
        return true;
    }

    int h2 = hash2(key);
    if (occupied2[h2] && table2[h2] == key){
        occupied2[h2] = false;
        return true;
    }

    Node* curr = stashHead;
    Node* prev = nullptr;
    while (curr != nullptr) {
        if (curr->key == key){
            if(prev == nullptr) {
                stashHead = curr->next;
            } else{
                prev->next = curr->next;
            }
            delete curr;
            return true;
        }
        prev = curr;
        curr = curr->next;
    }
    return false;
}

void KukuStash::debugPrint() const {
    std::cout << "\n \tСостояние таблицы \n";
    for (int i = 0; i < capacity; ++i) {
        std::cout << "[" << i << "] T1: "
                  << (occupied1[i] ? std::to_string(table1[i]) : "__")
                  << " | T2: "
                  << (occupied2[i] ? std::to_string(table2[i]) : "__") << "\n";
    }
    std::cout << "Stash (цепочка): ";
    Node* curr = stashHead;
    while (curr != nullptr) {
        std::cout << curr->key << " -> ";
        curr = curr->next;
    }
    std::cout << "nullptr\n...\n";
}