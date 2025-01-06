# Copyright © 2024-2025 Wenze Wei
#
# This file is part of EpochOS.
#
# This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
# You can obtain a copy of the GPL at
# https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
#
# Software distributed under the License is distributed on an "AS IS" basis,
# WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
# the specific language governing rights and limitations under the License.

import sys

if len(sys.argv) != 3:
    print('usage: ' + sys.argv[0] + ' <filename> <ident>', file=sys.stderr)
    sys.exit(1)

filename = sys.argv[1]
ident = sys.argv[2]

with open(filename, 'rb') as f:
    buf = f.read()

print('static const char ' + ident + '[] = {\n\t', end='')
for i in range(len(buf)):
    ch = buf[i:i+1]
    print('0x' + ch.hex() + ', ', end='')
print('\n};')
