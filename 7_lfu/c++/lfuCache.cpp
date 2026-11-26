#include "lfuCache.h"

LFUCache::LFUCache(int cap)
    : capacity(cap), min_freq(0), max_freq_cap(16), key_map(cap) {
    freq_lists = new doubly::DoublyLinkedList[max_freq_cap];
    for (int i = 0; i < max_freq_cap; ++i) {
        freq_lists[i].init();
    }
}

LFUCache::~LFUCache() {
    for (int i = 0; i < max_freq_cap; ++i) {
        while (freq_lists[i].head != nullptr) {
            freq_lists[i].pop_front();
        }
    }
    delete[] freq_lists;
}

std::string LFUCache::packData(int key, int val, int freq) {
    return std::to_string(key) + ":" + std::to_string(val) + ":" + std::to_string(freq);
}

void LFUCache::unpackData(const std::string& data, int& key, int& val, int& freq) {
    size_t p1 = data.find(':');
    size_t p2 = data.find(':', p1 + 1);
    key = std::stoi(data.substr(0, p1));
    val = std::stoi(data.substr(p1 + 1, p2 - p1 - 1));
    freq = std::stoi(data.substr(p2 + 1));
}

void LFUCache::ensureFreqCapacity(int freq) {
    if (freq < max_freq_cap) return;

    int new_cap = freq * 2 + 1;
    doubly::DoublyLinkedList* new_lists = new doubly::DoublyLinkedList[new_cap];
    for (int i = 0; i < max_freq_cap; ++i) {
        new_lists[i] = freq_lists[i];
    }
    for (int i = max_freq_cap; i < new_cap; ++i) {
        new_lists[i].init();
    }
    delete[] freq_lists;
    freq_lists = new_lists;
    max_freq_cap = new_cap;
}

void LFUCache::unlinkNode(doubly::DoublyLinkedList& list, doubly::Node* node) {
    if (node == list.head) {
        list.pop_front();
    } else if (node == list.tail) {
        list.pop_back();
    } else {
        node->prev->next = node->next;
        node->next->prev = node->prev;
        delete node;
    }
}

void LFUCache::updateFreq(doubly::Node* node) {
    int key, val, freq;
    unpackData(node->data, key, val, freq);

    unlinkNode(freq_lists[freq], node);

    if (freq == min_freq && freq_lists[freq].head == nullptr) {
        min_freq++;
    }

    int next_freq = freq + 1;
    ensureFreqCapacity(next_freq);

    freq_lists[next_freq].push_front(packData(key, val, next_freq));
    key_map.put(key, freq_lists[next_freq].head);
}

int LFUCache::get(int key) {
    if (capacity == 0) return -1;

    doubly::Node* node = key_map.get(key);
    if (node == nullptr) {
        return -1;
    }

    int k, val, freq;
    unpackData(node->data, k, val, freq);
    updateFreq(node);
    return val;
}

void LFUCache::set(int key, int value) {
    if (capacity == 0) return;

    doubly::Node* existing = key_map.get(key);
    if (existing != nullptr) {
        int k, old_val, freq;
        unpackData(existing->data, k, old_val, freq);
        existing->data = packData(key, value, freq);
        updateFreq(existing);
        return;
    }

    if (key_map.size() == capacity) {
        std::string tail_data = freq_lists[min_freq].get_back();
        int old_key, old_val, old_freq;
        unpackData(tail_data, old_key, old_val, old_freq);

        key_map.remove(old_key);
        freq_lists[min_freq].pop_back();
    }

    min_freq = 1;
    freq_lists[1].push_front(packData(key, value, 1));
    key_map.put(key, freq_lists[1].head);
}