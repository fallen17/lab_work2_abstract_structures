#ifndef HASH_SET
#define HASH_SET

#include <string>
#include <cstddef>

using namespace std;

class HashSet{
private:
    struct Node{
        string key;
        Node* next;
        Node(const string& val, Node* nxt = nullptr) : key(val), next(nxt){}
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

    bool add(const string& key);
    bool del(const string& key);
    bool contains(const string& key) const;

    void loadFromFile(const string& filename);
    void saveToFile(const string& filename) const;   
};

#endif