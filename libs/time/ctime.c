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

#include "../include/time.h"

/**
 * @brief Convert a time_t value to a string representing the local time.
 *
 * @param timer Pointer to a time_t value to convert.
 * @return A pointer to a string representing the time in the format "Day Mon DD HH:MM:SS YYYY".
 */
char *Sctime(const time_t *timer) {
    return Sasctime(Slocaltime(timer));
}
