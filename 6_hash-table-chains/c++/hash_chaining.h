#ifndef HASH_CHAINING_H
#define HASH_CHAINING_H

#include <string>

struct Node {
    std::string key;
    std::string value;
    Node* next;

    Node(const std::string& k, const std::string& v);
};

class HashTableChaining {
private:
    Node** buckets;
    int capacity;

    int hash(const std::string& key) const;

public:
    HashTableChaining(int cap);
    ~HashTableChaining();

    std::string find(const std::string& key) const;
    void insert(const std::string& key, const std::string& value);
    bool remove(const std::string& key);
    void debugPrint() const;
};

#endif