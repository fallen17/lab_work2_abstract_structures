#include "stack.h"
#include <algorithm>
#include <iostream>

using namespace std;

string removeInvPar(const string& s){
    stack::Stack st;
    st.init();

    string temp = "";
    for(char ch : s){
        if (ch == '('){
            st.push("(");
            temp += ch;

        } else if (ch == ')') {
            if (st.head != nullptr){
                st.pop();
                temp += ch;
            }
        } else temp += ch;
    }

    string result = "";
    for (int i = (int)temp.length() - 1; i >= 0; i--){
        if (temp[i] == '(' && st.head != nullptr){
            st.pop();
        } else result += temp[i];
    }
    
    reverse(result.begin(), result.end());
    return result;
}

int main(){
    std::string str;
    if (std::getline(std::cin, str)){
        std::cout << removeInvPar(str) << std::endl;
    }
    return 0;
}