#ifndef KUKU_HASH_H
#define KUKU_HASH_H

#include <string>

struct Entry {
    std::string key;
    std::string value;
    bool occupied;

    Entry();
};

struct Node {
    std::string key;
    std::string value;
    Node* next;

    Node(const std::string& k, const std::string& v);
};

class KukuStash {
private:
    Entry* table1;
    Entry* table2;
    int capacity;
    int maxLoop;
    Node* stashHead;

    int hash1(const std::string& key) const;
    int hash2(const std::string& key) const;
    void insertToStash(const std::string& key, const std::string& value);
    bool exists(const std::string& key) const;

public:
    KukuStash(int cap, int loopLimit = 10);
    ~KukuStash();

    std::string find(const std::string& key) const;
    void insert(const std::string& key, const std::string& value);
    bool remove(const std::string& key);
    void debugPrint() const;
};

#endif