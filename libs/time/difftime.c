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
 * @brief Calculate the difference between two time_t values.
 *
 * @param time1 The later time.
 * @param time2 The earlier time.
 * @return The difference in seconds between time1 and time2.
 */
double Sdifftime(time_t time1, time_t time2) {
    return (double)(time1 - time2);
}
