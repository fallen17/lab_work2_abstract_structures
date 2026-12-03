#ifndef HASH_SET
#define HASH_SET

using namespace std;

#include <string>
#include <cstddef>
#include <cstdint>

class HashSet {
private:
    struct Node {
        string key;
        string value;
        Node* next;
        Node(const string& k, const string& v, Node* nxt = nullptr) 
            : key(k), value(v), next(nxt) {}
    };

    Node** buckets;
    size_t capacity;
    size_t elementCount;

    size_t hashFunction(const string& key) const;
    void clear();

public:
    explicit HashSet(size_t initialCapacity = 1009);
    ~HashSet();

    HashSet(const HashSet& other) = delete;
    HashSet& operator=(const HashSet& other) = delete;

    void add(const string& key, const string& value);
    
    bool del(const string& key);
    
    bool get(const string& key, string& outValue) const;

    void loadFromFile(const string& filename);
    void saveToFile(const string& filename) const;   
};

#endif