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

double Satan2(double y, double x) {
    if (x == 0) {
        if (y > 0) {
            return M_PI / 2;
        } else if (y < 0) {
            return -M_PI / 2;
        } else {
            return NAN;
        }
    }

    return SAtan2(y, x);
}

double SAtan2(double y, double x) {
    if (x > 0) {
        return SAtan(y / x);
    } else if (x < 0 && y >= 0) {
        return SAtan(y / x) + M_PI;
    } else if (x < 0 && y < 0) {
        return SAtan(y / x) - M_PI;
    } else if (x == 0 && y > 0) {
        return M_PI / 2;
    } else if (x == 0 && y < 0) {
        return -M_PI / 2;
    }

    return NAN;
}