#include "HashSet.h"
#include <iostream>
#include <fstream>

HashSet::HashSet(size_t initialCapacity) : capacity(initialCapacity), elementCount(0) {
    buckets = new Node*[capacity];
    for (size_t i = 0; i < capacity; ++i) {
        buckets[i] = nullptr;
    }
}

HashSet::~HashSet() {
    clear();
    delete[] buckets;
}

void HashSet::clear() {
    for (size_t i = 0; i < capacity; ++i) {
        Node* curr = buckets[i];
        while (curr != nullptr) {
            Node* temp = curr;
            curr = curr->next;
            delete temp;
        }
        buckets[i] = nullptr;
    }
    elementCount = 0;
}

size_t HashSet::hashFunction(const string& key) const {
    uint64_t hash = 5381;
    for (char c : key) {
        hash = ((hash << 5) + hash) + (uint64_t)((unsigned char)c);
    }
    return (size_t)(hash % capacity);
}

void HashSet::add(const string& key, const string& value) {
    size_t idx = hashFunction(key);
    Node* curr = buckets[idx];

    while (curr != nullptr) {
        if (curr->key == key) {
            curr->value = value;
            return;
        }
        curr = curr->next;
    }

    Node* newNode = new Node(key, value, buckets[idx]);
    buckets[idx] = newNode;
    elementCount++;
}

bool HashSet::del(const string& key) {
    size_t idx = hashFunction(key);
    Node* curr = buckets[idx];
    Node* prev = nullptr;

    while (curr != nullptr) {
        if (curr->key == key) {
            if (prev == nullptr) {
                buckets[idx] = curr->next;
            } else {
                prev->next = curr->next;
            }
            delete curr;
            elementCount--;
            return true;
        }
        prev = curr;
        curr = curr->next;
    }
    return false;
}

bool HashSet::get(const string& key, string& outValue) const {
    size_t idx = hashFunction(key);
    Node* curr = buckets[idx];

    while (curr != nullptr) {
        if (curr->key == key) {
            outValue = curr->value;
            return true;
        }
        curr = curr->next;
    }
    return false;
}

void HashSet::loadFromFile(const string& filename) {
    ifstream in(filename);
    if (!in.is_open()) {
        return;
    }
    string key, val;
    while (in >> key >> val) {
        add(key, val);
    }
    in.close();
}

void HashSet::saveToFile(const string& filename) const {
    ofstream out(filename);
    if (!out.is_open()) {
        cerr << "Ошибка записи в файл: " << filename << endl;
        return;
    }

    for (size_t i = 0; i < capacity; ++i) {
        Node* curr = buckets[i];
        while (curr != nullptr) {
            out << curr->key << " " << curr->value << endl;
            curr = curr->next;
        }
    }
    out.close();
}