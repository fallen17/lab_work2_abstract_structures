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
        } else if (arg == "--query" && i + 1 < argc) {
            query = argv[++i];
        }
    }

    if (filename.empty() || query.empty()) {
        std::cerr << "Использование: " << argv[0] << " --file <путь> --query '<команда> <значение>'\n";
        return 1;
    }

    HashSet set;
    set.loadFromFile(filename);

    std::stringstream ss(query);
    std::string command, value;
    ss >> command >> value;

    if (command == "SETADD") {
        if (value.empty()) {
            std::cerr << "Ошибка: не указано значение для добавления\n";
            return 1;
        }
        if (set.add(value)) {
            set.saveToFile(filename);
            std::cout << "OK: Элемент '" << value << "' добавлен.\n";
        } else {
            std::cout << "INFO: Элемент '" << value << "' уже присутствует в множестве.\n";
        }
    } else if (command == "SETDEL") {
        if (value.empty()) {
            std::cerr << "Ошибка: не указано значение для удаления\n";
            return 1;
        }
        if (set.del(value)) {
            set.saveToFile(filename);
            std::cout << "OK: Элемент '" << value << "' удален.\n";
        } else {
            std::cout << "INFO: Элемент '" << value << "' не найден.\n";
        }
    } else if (command == "SET_AT") {
        if (value.empty()) {
            std::cerr << "Ошибка: не указано значение для проверки\n";
            return 1;
        }
        if (set.contains(value)) {
            std::cout << "true\n";
        } else {
            std::cout << "false\n";
        }
    } else {
        std::cerr << "Неизвестная команда: " << command << "\n";
        return 1;
    }

    return 0;
}