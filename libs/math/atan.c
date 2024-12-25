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

double Satan(double x) {
    if (x == 0) {
        return NAN;
    }
    return SAtan(x);
}

double SAtan(double x) {
    if (x > 1.0) {
        return M_PI / 2 - SAtan(1.0 / x);
    }
    if (x < -1.0) {
        return -M_PI / 2 - SAtan(1.0 / x);
    }

    double result = 0.0;
    double term = x;
    int n = 1;

    while (term != 0.0) {
        result += term;
        n += 2;
        term *= -x * x / (n * (n - 1));
    }

    return result;
}