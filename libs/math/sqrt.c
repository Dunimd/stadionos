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

#include "../include/math.h"

double Ssqrt(double x) {  
    if (x < 0) {  
        return NAN;
    }  
    if (x == 0) return 0;
    double guess = x / 2.0;
    double result;  

    while (true) {  
        result = 0.5 * (guess + x / guess);
        if (Sabsolute(result - guess) < EPSILON) {
            return result;  
        }  
        guess = result;  
    }  
}  