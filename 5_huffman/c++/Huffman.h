#ifndef HUFFMAN_H
#define HUFFMAN_H

#include "AVL.h"
#include <cstdint>
#include <string>

struct HuffNode {
    u_int8_t symbol;
    u_int64_t freq;
    HuffNode* left = nullptr;
    HuffNode* right = nullptr;
};

namespace Huffman {
    AVL::Node* buildFreqDictionary(const std::string& text);
    HuffNode* buildHuffmanTree(AVL::Node* dictRoot);
    void assignCodes(HuffNode* huffNode, AVL::Node* dictRoot, std::string& path);
    void printCodeTable(AVL::Node* dictRoot);
    std::string encode(const std::string& text, AVL::Node* dictRoot);
    std::string decode(const std::string& encoded, HuffNode* huffRoot);
    void freeHuffmanTree(HuffNode* node);
}

#endif