/*
 * Copyright (c) 2024 Wenze Wei
 *
 * This file is part of GenesisOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

#include "../include/string.h"

int Sisalnum(int c) {
    return (Sisalpha(c) || Sisdigit(c));
}  

int Sisalpha(int c) {
    return ((c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z'));  
}  

int Siscntrl(int c) {
    return (c >= 0 && c <= 31) || (c == 127);
}  

int Sisdigit(int c) {
    return (c >= '0' && c <= '9');  
}  

int Sisgraph(int c) {
    return (c > 32 && c < 127);
}  

int Sislower(int c) {
    return (c >= 'a' && c <= 'z');  
}  

int Sisprint(int c) {
    return (c >= 32 && c < 127);
}  

int Sispunct(int c) {
    return (Sisgraph(c) && !Sisalnum(c));
}  

int Sisspace(int c) {
    return (c == ' ' || c == '\t' || c == '\n' || c == '\v' || c == '\f' || c == '\r');  
}  

int Sisupper(int c) {
    return (c >= 'A' && c <= 'Z');  
}  

int Sisxdigit(int c) {
    return (Sisdigit(c) || (c >= 'A' && c <= 'F') || (c >= 'a' && c <= 'f'));
}  

int Stolower(int c) {
    if (Sisupper(c)) {
        return c + ('a' - 'A');
    }  
    return c;
}  

int Stoupper(int c) {
    if (Sislower(c)) {
        return c - ('a' - 'A');
    }  
    return c;
}  