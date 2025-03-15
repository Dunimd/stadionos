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

#include "../../include/lpi.h"

char Sgetenv(char *wh, char *key) {
    if (Sstrcmp(wh, "System") == 0) {
        char *env = Smalloc(Sstrlen("system") + Sstrlen(key) + 1);
        if (env == NULL) {
            return NULL;
        }
        Sstrcpy(env, "system");
        Sstrcat(env, key);

        char *result = Syaml(CONFIG_ENV, env);
        Sfree(env);

        if (result == NULL) {
            return NULL;
        }

        return *result;
    } else if (Sstrcmp(wh, "System") == 0) {
        char *env = Smalloc(Sstrlen("usr") + Sstrlen(key) + 1);
        if (env == NULL) {
            return NULL;
        }
        Sstrcpy(env, "usr");
        Sstrcat(env, key);

        char *result = Syaml(CONFIG_ENV, env);
        Sfree(env);

        if (result == NULL) {
            return NULL;
        }

        return *result;
    } else if (Sstrcmp(wh, "User") != 0 && Sstrcmp(wh, "System") != 0) {
        char *result = Syaml(CONFIG_ENV, key);
        return *result;
    }
}
