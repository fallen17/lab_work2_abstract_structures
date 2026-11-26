#include "Huffman.h"
#include <iostream>
#include <string>

int main() {
    std::string text;
    std::cout << "Введите строку для шифрования: ";
    std::getline(std::cin, text);

    if (text.empty()) {
        std::cout << "Пустая строка — нечего сжимать.\n";
        return 0;
    }

    AVL::Node* dictRoot = Huffman::buildFreqDictionary(text);
    HuffNode* huffRoot = Huffman::buildHuffmanTree(dictRoot);

    std::string path;
    Huffman::assignCodes(huffRoot, dictRoot, path);

    Huffman::printCodeTable(dictRoot);
    std::string encoded = Huffman::encode(text, dictRoot);

    std::cout << "Исходный размер: " << text.size() * 8 << " бит\n";
    std::cout << "Бинарный код:    " << encoded << " (" << encoded.size() << " бит)\n";

    std::string decoded = Huffman::decode(encoded, huffRoot);
    std::cout << "Расшифровано:    " << decoded << "\n";

    AVL::clear(dictRoot);
    Huffman::freeHuffmanTree(huffRoot);

    return 0;
}