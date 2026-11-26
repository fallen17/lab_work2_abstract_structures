#include "keyHashMap.h"

KeyHashMap::KeyHashMap(int cap) {
    bucket_count = cap > 0 ? cap * 2 + 1 : 11;
    current_size = 0;
    buckets = new Entry*[bucket_count];
    for (int i = 0; i < bucket_count; ++i) {
        buckets[i] = nullptr;
    }
}

KeyHashMap::~KeyHashMap() {
    for (int i = 0; i < bucket_count; ++i) {
        Entry* curr = buckets[i];
        while (curr != nullptr) {
            Entry* temp = curr;
            curr = curr->next;
            delete temp;
        }
    }
    delete[] buckets;
}

int KeyHashMap::hash(int key) const {
    int h = key % bucket_count;
    return h < 0 ? h + bucket_count : h;
}

int KeyHashMap::size() const {
    return current_size;
}

doubly::Node* KeyHashMap::get(int key) const {
    int idx = hash(key);
    Entry* curr = buckets[idx];
    while (curr != nullptr) {
        if (curr->key == key) {
            return curr->list_node;
        }
        curr = curr->next;
    }
    return nullptr;
}

void KeyHashMap::put(int key, doubly::Node* node) {
    int idx = hash(key);
    Entry* curr = buckets[idx];
    while (curr != nullptr) {
        if (curr->key == key) {
            curr->list_node = node;
            return;
        }
        curr = curr->next;
    }
    Entry* new_entry = new Entry{key, node, buckets[idx]};
    buckets[idx] = new_entry;
    current_size++;
}

void KeyHashMap::remove(int key) {
    int idx = hash(key);
    Entry* curr = buckets[idx];
    Entry* prev = nullptr;

    while (curr != nullptr) {
        if (curr->key == key) {
            if (prev == nullptr) {
                buckets[idx] = curr->next;
            } else {
                prev->next = curr->next;
            }
            delete curr;
            current_size--;
            return;
        }
        prev = curr;
        curr = curr->next;
    }
}