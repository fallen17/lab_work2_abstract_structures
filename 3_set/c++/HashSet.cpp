#include "HashSet.h"
#include <iostream>
#include <fstream>

HashSet::HashSet(size_t initialCapacity) : capacity(initialCapacity), elementCount(0){
    buckets = new Node*[capacity];
    for (size_t i = 0; i < capacity; ++i){
        buckets[i] = nullptr;
    }
}

HashSet::~HashSet(){
    clear();
    delete[] buckets;
}

void HashSet::clear(){
    for(size_t i = 0; i < capacity; ++i){
        Node* curr = buckets[i];
        while (curr != nullptr){
            Node* temp = curr;
            curr = curr->next;
            delete temp;
        }
        buckets[i] = nullptr;
    }
    elementCount = 0;
}

size_t HashSet::hashFunction(const string& key) const{
    u_int64_t hash = 5381;
    for (char c : key){
        hash = ((hash << 5) + hash) + static_cast<u_int64_t>(c);
    }
    return hash % capacity;
}

bool HashSet::add(const string& key){
    if (contains(key)){
        return false;
    }

    size_t idx = hashFunction(key);
    Node* newNode = new Node(key, buckets[idx]);
    buckets[idx] = newNode;
    elementCount++;
    return true;
}

bool HashSet::del(const string& key){
    size_t idx = hashFunction(key);
    Node* curr = buckets[idx];
    Node* prev = nullptr;

    while (curr != nullptr){
        if (curr->key == key){
            if (prev == nullptr){
                buckets[idx] = curr->next;
            } else {
                prev->next = curr->next;
            }
            delete curr;
            elementCount--;
            return true;
        }
        prev = curr;
        curr = curr->next;
    }
    return false;
}

bool HashSet::contains(const string& key) const{
    size_t idx = hashFunction(key);
    Node* curr = buckets[idx];

    while (curr != nullptr){
        if(curr->key == key){
            return true;
        }
        curr = curr->next;
    }
    return false;
}

void HashSet::loadFromFile(const string& filename){
    ifstream in(filename);
    if (!in.is_open()){
        return;
    }
    string val;
    while (in >> val){
        add(val);
    }
    in.close();
}

void HashSet::saveToFile(const string& filename) const{
    ofstream out(filename);
    if (!out.is_open()){
        cerr << " Ошибка записи в файл: " << filename << endl;
        return;
    }

    for(size_t i = 0; i < capacity; ++i){
        Node* curr = buckets[i];
        while(curr != nullptr){
            out << curr->key << endl;
            curr = curr->next;
        }
    }
    out.close();
}

