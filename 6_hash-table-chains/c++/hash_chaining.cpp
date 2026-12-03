#include "hash_chaining.h"
#include <iostream>
#include <string>

Node::Node(const std::string& k, const std::string& v)
    : key(k), value(v), next(nullptr) {}

HashTableChaining::HashTableChaining(int cap)
    : capacity(cap) {
    buckets = new Node*[capacity];
    for (int i = 0; i < capacity; ++i) {
        buckets[i] = nullptr;
    }
}

HashTableChaining::~HashTableChaining() {
    for (int i = 0; i < capacity; ++i) {
        Node* curr = buckets[i];
        while (curr != nullptr) {
            Node* temp = curr;
            curr = curr->next;
            delete temp;
        }
    }
    delete[] buckets;
}

int HashTableChaining::hash(const std::string& key) const {
    unsigned int sum = 0;
    int len = (int)key.length();

    for (int i = 0; i < len; i += 3) {
        unsigned int part = 0;
        for (int j = 0; j < 3 && (i + j) < len; ++j) {
            part = part * 256 + (unsigned char)key[i + j];
        }
        sum += part;
    }

    return (int)(sum % (unsigned int)capacity);
}

std::string HashTableChaining::find(const std::string& key) const {
    int index = hash(key);
    Node* curr = buckets[index];

    while (curr != nullptr) {
        if (curr->key == key) {
            return curr->value;
        }
        curr = curr->next;
    }

    return "";
}

void HashTableChaining::insert(const std::string& key, const std::string& value) {
    int index = hash(key);
    Node* curr = buckets[index];

    while (curr != nullptr) {
        if (curr->key == key) {
            curr->value = value;
            return;
        }
        curr = curr->next;
    }

    Node* newNode = new Node(key, value);
    newNode->next = buckets[index];
    buckets[index] = newNode;
}

bool HashTableChaining::remove(const std::string& key) {
    int index = hash(key);
    Node* curr = buckets[index];
    Node* prev = nullptr;

    while (curr != nullptr) {
        if (curr->key == key) {
            if (prev == nullptr) {
                buckets[index] = curr->next;
            } else {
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

void HashTableChaining::debugPrint() const {
    std::cout << "\n\tСостояние таблицы (метод цепочек)\n";
    for (int i = 0; i < capacity; ++i) {
        std::cout << "[" << i << "] : ";
        Node* curr = buckets[i];
        while (curr != nullptr) {
            std::cout << curr->key << ":" << curr->value << " -> ";
            curr = curr->next;
        }
        std::cout << "nullptr\n";
    }
    std::cout << "...\n";
}