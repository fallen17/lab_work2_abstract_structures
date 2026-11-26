#include "AVL.h"
#include <algorithm>
#include <iostream>

namespace AVL{
    int getHeight(Node* node){
        return node ? node->height : 0;
    }

    int getBalance(Node* node){
        return node ? getHeight(node->left) - getHeight(node->right) : 0;
    }

    void updateHeight(Node* node){
        if(node){
            node->height = 1 + std::max(getHeight(node->left), getHeight(node->right));
        }
    }

    Node* findMin(Node* node){
        while (node->left) node = node->left;
        return node;
    }

    Node* rotateLeft(Node* x){
        Node* y = x->right;
        Node* T2 = y->left;

        y->left = x;
        x->right = T2;

        updateHeight(x);
        updateHeight(y);
        return y;
    }

    Node* rotateRight(Node* y){
        Node* x = y->left;
        Node* T2 = x->right;

        x->right = y;
        y->left = T2;

        updateHeight(y);
        updateHeight(x);
        return x;
    }

    Node* balance(Node* node){
        if (!node) return node;

        updateHeight(node);
        int balanceFactor = getBalance(node);

        if(balanceFactor > 1 && getBalance(node->left) >= 0){
            return rotateRight(node);
        }
        if(balanceFactor < -1 && getBalance(node->right) <= 0){
            return rotateLeft(node);
        }
        if(balanceFactor > 1 && getBalance(node->left) < 0){
            node->left = rotateLeft(node->left);
            return rotateRight(node);    
        }
        if(balanceFactor < -1 && getBalance(node->right) > 0){
            node->right = rotateRight(node->right);
            return rotateLeft(node);
        }

        return node;
    }

    Node* insert(Node* node, u_int64_t key, HuffNode* payload){
        if(!node) return new Node(key, payload);

        if(key < node->key){
            node->left = insert(node->left, key, payload);
        }
        else if (key > node->key){
            node->right = insert(node->right, key, payload);
        }
        else{
            node->freq++;
            return node;
        }
        return balance(node);
    }

    Node* search(Node* node, u_int64_t key){
        if (!node || node->key == key){
            return node;
        }

        if (key < node->key){
            return search(node->left, key);
        }
        return search(node->right, key);
    }

    Node* remove(Node* node, u_int64_t key){
        if (!node) return nullptr;

        if(key < node->key){
            node->left = remove(node->left, key);
        }
        else if(key > node->key){
            node->right = remove(node->right, key);
        }
        else{
            if(!node->left || !node->right){
                Node* temp = node->left ? node->left : node->right;

                if(!temp){
                    temp = node;
                    node = nullptr;
                }
                else{
                    *node = *temp;
                }
                delete temp;
            }
            else{
                Node* temp = findMin(node->right);
                node->key = temp->key;
                node->freq = temp->freq;
                node->code = temp->code;
                node->huffPayload = temp->huffPayload;
                node->right = remove(node->right, temp->key);
            }
        }

        if(!node) return nullptr;
        return balance(node);
    }
    
    void clear(Node* node){
        if(!node) return;
        clear(node->left);
        clear(node->right);
        delete node;
    }

    void print(Node* root, const std::string& prefix, bool isLeft) {
        if (root == nullptr) {return;}

        std::cout << prefix;
        std::cout << (isLeft ? "├── " : "└── ");
        std::cout << root->key << " (h:" << root->height << ")\n";

        print(root->left, prefix + (isLeft ? "│   " : "    "), true);
        print(root->right, prefix + (isLeft ? "│   " : "    "), false);
    }
}