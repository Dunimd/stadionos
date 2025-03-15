/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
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

/**
 * @brief Splits a double into its integer and fractional parts.
 *
 * This function splits the given double value into its integer and fractional parts.
 *
 * @param x The double value to split.
 * @param integer A pointer to store the integer part.
 * @return double The fractional part of x.
 */
double Smodf(double x, double *integer) {  
    *integer = (double)((int)x);  
    return x - *integer;  
}
