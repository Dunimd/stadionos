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

#include "../include/onatw/shaders.h"

#include <stdlib.h>

static GLuint CompileShader(GLenum type, const char* source) {
    GLuint shader = glCreateShader(type);
    glShaderSource(shader, 1, &source, NULL);
    glCompileShader(shader);
    return shader;
}

OnatwShader* OnatwShaderCreate(const char* vertSource, const char* fragSource) {
    OnatwShader* shader = malloc(sizeof(OnatwShader));
    
    GLuint vert = CompileShader(GL_VERTEX_SHADER, vertSource);
    GLuint frag = CompileShader(GL_FRAGMENT_SHADER, fragSource);
    
    shader->Program = glCreateProgram();
    glAttachShader(shader->Program, vert);
    glAttachShader(shader->Program, frag);
    glLinkProgram(shader->Program);
    
    glDeleteShader(vert);
    glDeleteShader(frag);
    
    shader->PositionAttr = glGetAttribLocation(shader->Program, "position");
    shader->ColorUniform = glGetUniformLocation(shader->Program, "color");
    
    return shader;
}

void OnatwShaderDestroy(OnatwShader* shader) {
    glDeleteProgram(shader->Program);
    free(shader);
}
