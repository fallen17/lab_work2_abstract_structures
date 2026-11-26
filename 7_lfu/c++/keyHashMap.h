#ifndef KEY_HASH_MAP_H
#define KEY_HASH_MAP_H

#include "list.h"

class KeyHashMap {
private:
    struct Entry {
        int key;
        doubly::Node* list_node;
        Entry* next;
    };

    Entry** buckets;
    int bucket_count;
    int current_size;

    int hash(int key) const;

public:
    explicit KeyHashMap(int cap);
    ~KeyHashMap();

    int size() const;
    doubly::Node* get(int key) const;
    void put(int key, doubly::Node* node);
    void remove(int key);
};

#endif