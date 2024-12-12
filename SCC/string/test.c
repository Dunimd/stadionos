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

#include <stdio.h>
#include <string.h>  
#include <assert.h>  
#include "string.h"

void test_Smemchr() {
    const char *s = "Hello, World!";
    printf("String s: %s\n", s);
    printf("Length of s: %zu\n", strlen(s));
    char *result = Smemchr(s, 'W', strlen(s));
    printf("Result of Smemchr: %p, Expected: %p\n", (void*)result, (void*)(s + 7));
    assert(result == s + 7);

    result = Smemchr(s, 'x', strlen(s));
    printf("Result of Smemchr for 'x': %p\n", (void*)result);
    assert(result == NULL);

    printf("Smemchr tests passed.\n");
}

void test_Smemcmp() {  
    const char *s1 = "Hello";  
    const char *s2 = "Hello";  
    const char *s3 = "Hellz";  

    assert(Smemcmp(s1, s2, 5) == 0);  
    assert(Smemcmp(s1, s3, 5) < 0);  
    
    printf("Smemcmp tests passed.\n");  
}  

void test_Smemcpy() {  
    char dest[20];  
    Smemcpy(dest, "Hello", 6); // 6 to include the null terminator  
    assert(strcmp(dest, "Hello") == 0);  
    
    printf("Smemcpy tests passed.\n");  
}  

void test_Sstrcat() {  
    char dest[20] = "Hello";  
    Sstrcat(dest, ", World!");  
    assert(strcmp(dest, "Hello, World!") == 0);  
    
    printf("Sstrcat tests passed.\n");  
}  

void test_Sstrchr() {  
    const char *s = "Hello, World!";  
    char *result = Sstrchr(s, 'W');  
    assert(result == s + 7);  

    result = Sstrchr(s, 'x');  
    assert(result == NULL);  
    
    printf("Sstrchr tests passed.\n");  
}  

void test_Sstrcmp() {  
    const char *s1 = "Hello";  
    const char *s2 = "Hello";  
    const char *s3 = "Hellz";  

    assert(Sstrcmp(s1, s2) == 0);  
    assert(Sstrcmp(s1, s3) < 0);  
    
    printf("Sstrcmp tests passed.\n");  
}  

void test_Sstrlen() {  
    assert(Sstrlen("Hello") == 5);  
    assert(Sstrlen("") == 0);  
    
    printf("Sstrlen tests passed.\n");  
}  

void test_ctype() {
    char c = 'g';

    printf("isalpha(%c): %d\n", c, Sisalpha(c));
    printf("isdigit('%c'): %d\n", c, Sisdigit(c));
    printf("islower('%c'): %d\n", c, Sislower(c));
    printf("toupper('%c'): %c\n", c, Stoupper(c));

}

int main() {  
    test_Smemchr();  
    test_Smemcmp();  
    test_Smemcpy();  
    test_Sstrcat();  
    test_Sstrchr();  
    test_Sstrcmp();  
    test_Sstrlen();
    test_ctype();

    printf("All tests passed.\n");  
    return 0;  
}