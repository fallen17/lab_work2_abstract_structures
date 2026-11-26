#ifndef AVL_H
#define AVL_H

#include <string>

struct HuffNode;

namespace AVL{
    struct Node{
        u_int64_t key;
        u_int64_t freq;
        std::string code;
        HuffNode* huffPayload;
        int height;
        Node* left;
        Node* right;

        Node(u_int64_t k, HuffNode* payload = nullptr) : key(k), huffPayload(payload)
        , left(nullptr), right(nullptr)
        , height(1), freq(1){}
};

    int getHeight(Node* node);
    int getBalance(Node* node);
    void updateHeight(Node* node);
    Node* findMin(Node* node);

    Node* rotateLeft(Node* x);
    Node* rotateRight(Node* y);
    Node* balance(Node* node);

    Node* insert(Node* node, u_int64_t key, HuffNode* payload = nullptr);
    Node* search(Node* node, u_int64_t key);
    Node* remove(Node* node, u_int64_t key);
    void clear(Node* node);
    void print(Node* root, const std::string& prefix = "", bool isLeft = true);
}


#endif