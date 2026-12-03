#include "HashSet.h"
#include <iostream>
#include <sstream>
#include <string>

int main(int argc, char* argv[]) {
    std::string filename;
    std::string query;

    for (int i = 1; i < argc; ++i) {
        std::string arg = argv[i];
        if (arg == "--file" && i + 1 < argc) {
            filename = argv[++i];
        } else if (arg == "--query") {
            while (i + 1 < argc && argv[i + 1][0] != '-') {
                if (!query.empty()) {
                    query += " ";
                }
                query += argv[++i];
            }
        }
    }

    if (filename.empty() || query.empty()) {
        std::cerr << "Использование: " << argv[0] << " --file <путь> --query '<команда> <ключ> [значение]'\n";
        return 1;
    }

    HashSet table;
    table.loadFromFile(filename);

    std::stringstream ss(query);
    std::string command, key, value;
    ss >> command >> key >> value;

    if (command == "HSET" || command == "ADD") {
        if (key.empty() || value.empty()) {
            std::cerr << "Ошибка: необходимо указать ключ и значение\n";
            return 1;
        }
        table.add(key, value);
        table.saveToFile(filename);
        std::cout << "OK: ['" << key << "' -> '" << value << "'] сохранено.\n";
    } else if (command == "HDEL" || command == "DEL") {
        if (key.empty()) {
            std::cerr << "Ошибка: не указан ключ для удаления\n";
            return 1;
        }
        if (table.del(key)) {
            table.saveToFile(filename);
            std::cout << "OK: Ключ '" << key << "' удален.\n";
        } else {
            std::cout << "INFO: Ключ '" << key << "' не найден.\n";
        }
    } else if (command == "HGET" || command == "GET") {
        if (key.empty()) {
            std::cerr << "Ошибка: не указан ключ для поиска\n";
            return 1;
        }
        std::string foundValue;
        if (table.get(key, foundValue)) {
            std::cout << foundValue << "\n";
        } else {
            std::cout << "INFO: Ключ '" << key << "' не найден.\n";
        }
    } else {
        std::cerr << "Неизвестная команда: " << command << "\n";
        return 1;
    }

    return 0;
}