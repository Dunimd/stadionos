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
 * @brief Convert a time_t value to a broken-down time structure based on UTC.
 *
 * @param timer Pointer to a time_t value to convert.
 * @return A pointer to a Ttm structure containing the converted time.
 */
struct Ttm *Sgmtime(const time_t *timer) {
    return Slocaltime(timer);
}
