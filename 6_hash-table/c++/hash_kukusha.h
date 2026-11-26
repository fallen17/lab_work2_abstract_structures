#ifndef KUKU_HASH_H
#define KUKU_HASH_H

struct Node{
    int key;
    Node* next;
    Node(int k);
};

class KukuStash{
private:
    int* table1;
    int* table2;
    bool* occupied1;
    bool* occupied2;
    int capacity;
    int maxLoop;
    Node* stashHead;

    int hash1(int key) const;
    int hash2(int key) const;
    void insertToStash(int key);

public:
    KukuStash(int cap, int loopLimit = 10);
    ~KukuStash();

    bool contains(int key) const;
    void insert(int key);
    bool remove(int key);
    void debugPrint() const;
};


#endif