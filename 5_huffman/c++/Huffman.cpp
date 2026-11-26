#include "Huffman.h"
#include <iomanip>
#include <iostream>

namespace {
    void popQueFromDict(AVL::Node* dictNode, AVL::Node*& pqRoot, u_int32_t& nextId) {
        if (!dictNode) return;
        popQueFromDict(dictNode->left, pqRoot, nextId);

        u_int8_t sym = (u_int8_t)(dictNode->key);
        HuffNode* leaf = new HuffNode{sym, dictNode->freq};

        u_int64_t compositeKey = (dictNode->freq << 32) | (nextId++);
        pqRoot = AVL::insert(pqRoot, compositeKey, leaf);

        popQueFromDict(dictNode->right, pqRoot, nextId);
    }

    void printTableRows(AVL::Node* dictNode) {
        if (!dictNode) return;
        printTableRows(dictNode->left);

        char sym = (char)(dictNode->key);
        std::string symLabel;
        if (sym == ' ') symLabel = "' ' (space)";
        else if (sym == '\t') symLabel = "'\\t'";
        else symLabel = std::string("'") + sym + "'";

        std::cout << "| " << std::left << std::setw(12) << symLabel
                  << "| " << std::setw(10) << dictNode->freq
                  << "| " << std::setw(16) << dictNode->code << "|\n";

        printTableRows(dictNode->right);
    }
}

namespace Huffman {
    AVL::Node* buildFreqDictionary(const std::string& text) {
        AVL::Node* dictRoot = nullptr;
        for (unsigned char c : text) {
            dictRoot = AVL::insert(dictRoot, c);
        }
        return dictRoot;
    }

    HuffNode* buildHuffmanTree(AVL::Node* dictRoot) {
        if (!dictRoot) return nullptr;

        AVL::Node* pqRoot = nullptr;
        u_int32_t nextId = 0;
        popQueFromDict(dictRoot, pqRoot, nextId);
        size_t pqSize = nextId;

        while (pqSize > 1) {
            AVL::Node* min1 = AVL::findMin(pqRoot);
            HuffNode* left = min1->huffPayload;
            pqRoot = AVL::remove(pqRoot, min1->key);
            pqSize--;

            AVL::Node* min2 = AVL::findMin(pqRoot);
            HuffNode* right = min2->huffPayload;
            pqRoot = AVL::remove(pqRoot, min2->key);
            pqSize--;

            HuffNode* parent = new HuffNode{0, left->freq + right->freq, left, right};
            u_int64_t compositeKey = (parent->freq << 32) | (nextId++);
            pqRoot = AVL::insert(pqRoot, compositeKey, parent);
            pqSize++;
        }

        HuffNode* huffRoot = pqRoot ? AVL::findMin(pqRoot)->huffPayload : nullptr;
        AVL::clear(pqRoot);
        return huffRoot;
    }

    void assignCodes(HuffNode* huffNode, AVL::Node* dictRoot, std::string& path) {
        if (!huffNode) return;
        if (!huffNode->left && !huffNode->right) {
            AVL::Node* entry = AVL::search(dictRoot, huffNode->symbol);
            if (entry) {
                entry->code = path.empty() ? "0" : path;
            }
            return;
        }
        path.push_back('0');
        assignCodes(huffNode->left, dictRoot, path);
        path.pop_back();

        path.push_back('1');
        assignCodes(huffNode->right, dictRoot, path);
        path.pop_back();
    }

    void printCodeTable(AVL::Node* dictRoot) {
        std::cout << "\n+-------------+-----------+-----------------+\n";
        std::cout << "| Символ      | Частота   | Код Хаффмана    |\n";
        std::cout << "+-------------+-----------+-----------------+\n";
        printTableRows(dictRoot);
        std::cout << "+-------------+-----------+-----------------+\n\n";
    }

    std::string encode(const std::string& text, AVL::Node* dictRoot) {
        std::string encoded;
        for (unsigned char c : text) {
            AVL::Node* entry = AVL::search(dictRoot, c);
            if (entry) {
                encoded += entry->code;
            }
        }
        return encoded;
    }

    std::string decode(const std::string& encoded, HuffNode* huffRoot) {
        if (!huffRoot || encoded.empty()) return "";

        std::string result;
        if (!huffRoot->left && !huffRoot->right) {
            result.assign(encoded.size(), (char)(huffRoot->symbol));
            return result;
        }

        HuffNode* curr = huffRoot;
        for (char bit : encoded) {
            curr = (bit == '1') ? curr->right : curr->left;
            if (!curr->left && !curr->right) {
                result.push_back((char)(curr->symbol));
                curr = huffRoot;
            }
        }
        return result;
    }

    void freeHuffmanTree(HuffNode* node) {
        if (!node) return;
        freeHuffmanTree(node->left);
        freeHuffmanTree(node->right);
        delete node;
    }
}