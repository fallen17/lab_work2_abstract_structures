mod avl;
mod huffman;

use std::io::{self, Write};

fn main() {
    print!("Введите строку для шифрования: ");
    let _ = io::stdout().flush();

    let (input_list, byte_count) = huffman::read_input_list();
    if byte_count == 0 {
        println!("Пустая строка — нечего сжимать.");
        return;
    }

    let mut dict_root = huffman::build_freq_dictionary(&input_list);
    let huff_root = huffman::build_huffman_tree(&dict_root);

    let mut path = huffman::HuffCode::default();
    huffman::assign_codes(&huff_root, &mut dict_root, &mut path);

    huffman::print_code_table(&dict_root);
    let (encoded_chunks, total_bits) = huffman::encode(&input_list, &dict_root);

    println!("Исходный размер: {} бит", byte_count * 8);
    print!("Бинарный код:    ");
    let mut curr_chunk = &encoded_chunks;
    while let Some(chunk) = curr_chunk {
        for i in 0..chunk.len {
            let bit = ((chunk.bits >> i) & 1) == 1;
            print!("{}", if bit { '1' } else { '0' });
        }
        curr_chunk = &chunk.next;
    }
    println!(" ({} бит)", total_bits);

    let decoded_list = huffman::decode(&encoded_chunks, &huff_root);
    print!("Расшифровано:    ");
    let mut out = io::stdout().lock();
    let mut curr_dec = &decoded_list;
    while let Some(node) = curr_dec {
        let _ = out.write_all(&[node.byte]);
        curr_dec = &node.next;
    }
    let _ = out.write_all(b"\n");
}