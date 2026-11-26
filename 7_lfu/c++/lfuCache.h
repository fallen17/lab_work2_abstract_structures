#ifndef LFU_CACHE_H
#define LFU_CACHE_H

#include <string>
#include "list.h"
#include "keyHashMap.h"

class LFUCache {
private:
    int capacity;
    int min_freq;
    int max_freq_cap;
    KeyHashMap key_map;
    doubly::DoublyLinkedList* freq_lists;

    static std::string packData(int key, int val, int freq);
    static void unpackData(const std::string& data, int& key, int& val, int& freq);

    void ensureFreqCapacity(int freq);
    void unlinkNode(doubly::DoublyLinkedList& list, doubly::Node* node);
    void updateFreq(doubly::Node* node);

public:
    explicit LFUCache(int cap);
    ~LFUCache();

    int get(int key);
    void set(int key, int value);
};

#endif