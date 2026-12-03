#include "hash_kukusha.h"
#include <iostream>
#include <string>

Entry::Entry() : occupied(false) {}

Node::Node(const std::string& k, const std::string& v)
    : key(k), value(v), next(nullptr) {}

KukuStash::KukuStash(int cap, int loopLimit)
    : capacity(cap), maxLoop(loopLimit), stashHead(nullptr) {
    table1 = new Entry[capacity];
    table2 = new Entry[capacity];
}

KukuStash::~KukuStash() {
    delete[] table1;
    delete[] table2;

    while (stashHead != nullptr) {
        Node* temp = stashHead;
        stashHead = stashHead->next;
        delete temp;
    }
}

int KukuStash::hash1(const std::string& key) const {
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

int KukuStash::hash2(const std::string& key) const {
    unsigned int sum = 0;
    int len = (int)key.length();
    int blockIndex = 0;

    for (int i = 0; i < len; i += 3) {
        unsigned int part = 0;
        int chunkLen = (len - i < 3) ? (len - i) : 3;

        if (blockIndex % 2 == 1) {
            for (int j = chunkLen - 1; j >= 0; --j) {
                part = part * 256 + (unsigned char)key[i + j];
            }
        } else {
            for (int j = 0; j < chunkLen; ++j) {
                part = part * 256 + (unsigned char)key[i + j];
            }
        }

        sum += part;
        ++blockIndex;
    }

    if (sum == 0) sum = 1;

    return (int)(sum % (unsigned int)capacity);
}

void KukuStash::insertToStash(const std::string& key, const std::string& value) {
    Node* newNode = new Node(key, value);
    newNode->next = stashHead;
    stashHead = newNode;
}

bool KukuStash::exists(const std::string& key) const {
    int h1 = hash1(key);
    if (table1[h1].occupied && table1[h1].key == key) return true;

    int h2 = hash2(key);
    if (table2[h2].occupied && table2[h2].key == key) return true;

    Node* curr = stashHead;
    while (curr != nullptr) {
        if (curr->key == key) return true;
        curr = curr->next;
    }
    return false;
}

std::string KukuStash::find(const std::string& key) const {
    int h1 = hash1(key);
    if (table1[h1].occupied && table1[h1].key == key) {
        return table1[h1].value;
    }

    int h2 = hash2(key);
    if (table2[h2].occupied && table2[h2].key == key) {
        return table2[h2].value;
    }

    Node* curr = stashHead;
    while (curr != nullptr) {
        if (curr->key == key) {
            return curr->value;
        }
        curr = curr->next;
    }
    return "";
}

void KukuStash::insert(const std::string& key, const std::string& value) {
    int h1Init = hash1(key);
    if (table1[h1Init].occupied && table1[h1Init].key == key) {
        table1[h1Init].value = value;
        return;
    }

    int h2Init = hash2(key);
    if (table2[h2Init].occupied && table2[h2Init].key == key) {
        table2[h2Init].value = value;
        return;
    }

    Node* curr = stashHead;
    while (curr != nullptr) {
        if (curr->key == key) {
            curr->value = value;
            return;
        }
        curr = curr->next;
    }

    std::string currentKey = key;
    std::string currentValue = value;
    int tableId = 1;

    for (int step = 0; step < maxLoop * 2; ++step) {
        if (tableId == 1) {
            int h1 = hash1(currentKey);
            if (!table1[h1].occupied) {
                table1[h1].key = currentKey;
                table1[h1].value = currentValue;
                table1[h1].occupied = true;
                return;
            }
            if (table1[h1].key == currentKey) { break; }

            std::string evictedKey = table1[h1].key;
            std::string evictedVal = table1[h1].value;
            table1[h1].key = currentKey;
            table1[h1].value = currentValue;
            currentKey = evictedKey;
            currentValue = evictedVal;
            tableId = 2;
        } else {
            int h2 = hash2(currentKey);
            if (!table2[h2].occupied) {
                table2[h2].key = currentKey;
                table2[h2].value = currentValue;
                table2[h2].occupied = true;
                return;
            }
            if (table2[h2].key == currentKey) { break; }

            std::string evictedKey = table2[h2].key;
            std::string evictedVal = table2[h2].value;
            table2[h2].key = currentKey;
            table2[h2].value = currentValue;
            currentKey = evictedKey;
            currentValue = evictedVal;
            tableId = 1;
        }
    }

    if (!exists(currentKey)) {
        std::cout << "Лимит итераций исчерпан. Ключ \"" << currentKey << "\" ушел в список\n";
        insertToStash(currentKey, currentValue);
    }
}

bool KukuStash::remove(const std::string& key) {
    int h1 = hash1(key);
    if (table1[h1].occupied && table1[h1].key == key) {
        table1[h1].occupied = false;
        table1[h1].key.clear();
        table1[h1].value.clear();
        return true;
    }

    int h2 = hash2(key);
    if (table2[h2].occupied && table2[h2].key == key) {
        table2[h2].occupied = false;
        table2[h2].key.clear();
        table2[h2].value.clear();
        return true;
    }

    Node* curr = stashHead;
    Node* prev = nullptr;
    while (curr != nullptr) {
        if (curr->key == key) {
            if (prev == nullptr) {
                stashHead = curr->next;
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

void KukuStash::debugPrint() const {
    std::cout << "\n \tСостояние таблицы \n";
    for (int i = 0; i < capacity; ++i) {
        std::cout << "[" << i << "] T1: "
                  << (table1[i].occupied ? (table1[i].key + ":" + table1[i].value) : "__")
                  << " | T2: "
                  << (table2[i].occupied ? (table2[i].key + ":" + table2[i].value) : "__") << "\n";
    }
    std::cout << "Stash (цепочка): ";
    Node* curr = stashHead;
    while (curr != nullptr) {
        std::cout << curr->key << ":" << curr->value << " -> ";
        curr = curr->next;
    }
    std::cout << "nullptr\n...\n";
}