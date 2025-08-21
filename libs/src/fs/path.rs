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

use alloc::vec::Vec;
use alloc::string::String;
use alloc::string::ToString;

/// 路径分隔符
pub const PATH_SEPARATOR: char = '/';
pub const PATH_SEPARATOR_STR: &str = "/";

/// 路径组件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathComponent {
    RootDir,
    CurDir,
    ParentDir,
    Normal(&'static str),
}

/// 路径解析器
#[derive(Debug, Clone)]
pub struct Path {
    pub components: Vec<String>,
    pub is_absolute: bool,
    pub has_trailing_separator: bool,
}

impl Path {
    pub fn new(path: &str) -> Self {
        let mut components = Vec::new();
        let mut current = String::new();
        let mut is_absolute = false;
        let mut has_trailing_separator = false;
        
        if path.starts_with(PATH_SEPARATOR_STR) {
            is_absolute = true;
        }
        
        for ch in path.chars() {
            if ch == PATH_SEPARATOR {
                if !current.is_empty() {
                    components.push(current.clone());
                    current.clear();
                }
                has_trailing_separator = true;
            } else {
                current.push(ch);
                has_trailing_separator = false;
            }
        }
        
        if !current.is_empty() {
            components.push(current);
        }
        
        // 清理路径
        let mut cleaned = Vec::new();
        for component in components {
            match component.as_str() {
                "." => continue,
                ".." => {
                    if let Some(last) = cleaned.last() {
                        if last != ".." {
                            cleaned.pop();
                        } else {
                            cleaned.push(component);
                        }
                    } else if !is_absolute {
                        cleaned.push(component);
                    }
                },
                _ => cleaned.push(component),
            }
        }
        
        Self {
            components: cleaned,
            is_absolute,
            has_trailing_separator,
        }
    }
    
    pub fn is_absolute(&self) -> bool {
        self.is_absolute
    }
    
    pub fn is_relative(&self) -> bool {
        !self.is_absolute
    }
    
    pub fn has_root(&self) -> bool {
        self.is_absolute
    }
    
    pub fn is_empty(&self) -> bool {
        self.components.is_empty() && !self.is_absolute
    }
    
    pub fn file_name(&self) -> Option<&str> {
        self.components.last().map(|s| s.as_str())
    }
    
    pub fn extension(&self) -> Option<&str> {
        self.file_name().and_then(|name| {
            name.rfind('.').map(|pos| &name[pos + 1..])
        })
    }
    
    pub fn file_stem(&self) -> Option<&str> {
        self.file_name().map(|name| {
            name.rfind('.').map(|pos| &name[..pos]).unwrap_or(name)
        })
    }
    
    pub fn parent(&self) -> Option<Self> {
        if self.components.is_empty() {
            if self.is_absolute {
                return None;
            } else {
                return Some(Self::new(".."));
            }
        }
        
        let mut parent = self.clone();
        parent.components.pop();
        
        Some(parent)
    }
    
    pub fn join(&self, other: &Self) -> Self {
        if other.is_absolute() {
            return other.clone();
        }
        
        let mut new_components = self.components.clone();
        new_components.extend(other.components.clone());
        
        Self {
            components: new_components,
            is_absolute: self.is_absolute,
            has_trailing_separator: other.has_trailing_separator,
        }
    }
    
    pub fn normalize(&self) -> Self {
        let mut normalized = Vec::new();
        
        for component in &self.components {
            match component.as_str() {
                "." => continue,
                ".." => {
                    if let Some(last) = normalized.last() {
                        if last != ".." {
                            normalized.pop();
                        } else {
                            normalized.push(component.clone());
                        }
                    } else if !self.is_absolute {
                        normalized.push(component.clone());
                    }
                },
                _ => normalized.push(component.clone()),
            }
        }
        
        Self {
            components: normalized,
            is_absolute: self.is_absolute,
            has_trailing_separator: self.has_trailing_separator,
        }
    }
    
    pub fn starts_with(&self, other: &Self) -> bool {
        if self.components.len() < other.components.len() {
            return false;
        }
        
        self.components[..other.components.len()] == other.components[..]
    }
    
    pub fn ends_with(&self, other: &Self) -> bool {
        if self.components.len() < other.components.len() {
            return false;
        }
        
        let offset = self.components.len() - other.components.len();
        self.components[offset..] == other.components[..]
    }
    
    pub fn components(&self) -> &[String] {
        &self.components
    }
    
    pub fn to_string(&self) -> String {
        let mut result = String::new();
        
        if self.is_absolute {
            result.push(PATH_SEPARATOR);
        }
        
        for (i, component) in self.components.iter().enumerate() {
            if i > 0 {
                result.push(PATH_SEPARATOR);
            }
            result.push_str(component);
        }
        
        if self.has_trailing_separator && !self.components.is_empty() {
            result.push(PATH_SEPARATOR);
        }
        
        result
    }
    
    pub fn to_path_buf(&self) -> PathBuf {
        PathBuf::new(&self.to_string())
    }
}

/// 可变路径缓冲区
#[derive(Debug, Clone)]
pub struct PathBuf {
    pub inner: String,
}

impl PathBuf {
    pub fn new(path: &str) -> Self {
        Self {
            inner: path.to_string(),
        }
    }
    
    pub fn push(&mut self, path: &str) {
        if path.is_empty() {
            return;
        }
        
        if !self.inner.ends_with(PATH_SEPARATOR) && !self.inner.is_empty() {
            self.inner.push(PATH_SEPARATOR);
        }
        
        self.inner.push_str(path);
    }
    
    pub fn pop(&mut self) -> bool {
        match self.inner.rfind(PATH_SEPARATOR) {
            Some(pos) => {
                self.inner.truncate(pos);
                true
            },
            None => {
                if !self.inner.is_empty() {
                    self.inner.clear();
                    true
                } else {
                    false
                }
            }
        }
    }
    
    pub fn set_file_name(&mut self, file_name: &str) {
        if let Some(pos) = self.inner.rfind(PATH_SEPARATOR) {
            self.inner.truncate(pos + 1);
            self.inner.push_str(file_name);
        } else {
            self.inner = file_name.to_string();
        }
    }
    
    pub fn set_extension(&mut self, extension: &str) {
        if let Some(pos) = self.inner.rfind('.') {
            if let Some(sep_pos) = self.inner.rfind(PATH_SEPARATOR) {
                if pos > sep_pos {
                    self.inner.truncate(pos + 1);
                    self.inner.push_str(extension);
                    return;
                }
            } else {
                self.inner.truncate(pos + 1);
                self.inner.push_str(extension);
                return;
            }
        }
        
        if !extension.is_empty() {
            self.inner.push('.');
            self.inner.push_str(extension);
        }
    }
    
    pub fn clear(&mut self) {
        self.inner.clear();
    }
    
    pub fn as_path(&self) -> Path {
        Path::new(&self.inner)
    }
    
    pub fn into_path_buf(self) -> PathBuf {
        self
    }
}

impl From<&str> for PathBuf {
    fn from(s: &str) -> Self {
        PathBuf::new(s)
    }
}

impl From<String> for PathBuf {
    fn from(s: String) -> Self {
        PathBuf { inner: s }
    }
}

/// 路径工具函数
pub struct PathUtils;

impl PathUtils {
    pub fn is_separator(c: char) -> bool {
        c == PATH_SEPARATOR
    }
    
    pub fn has_extension(path: &str) -> bool {
        Path::new(path).extension().is_some()
    }
    
    pub fn is_absolute_path(path: &str) -> bool {
        path.starts_with(PATH_SEPARATOR_STR)
    }
    
    pub fn is_relative_path(path: &str) -> bool {
        !Self::is_absolute_path(path)
    }
    
    pub fn normalize_path(path: &str) -> String {
        Path::new(path).normalize().to_string()
    }
    
    pub fn join_paths(paths: &[&str]) -> String {
        if paths.is_empty() {
            return String::new();
        }
        
        let mut result = paths[0].to_string();
        for path in &paths[1..] {
            if !result.ends_with(PATH_SEPARATOR_STR) {
                result.push(PATH_SEPARATOR);
            }
            result.push_str(path);
        }
        
        Path::new(&result).normalize().to_string()
    }
    
    pub fn relative_path(from: &str, to: &str) -> String {
        let from_path = Path::new(from);
        let to_path = Path::new(to);
        
        if from_path.is_absolute() != to_path.is_absolute() {
            return to_path.to_string();
        }
        
        let from_components = from_path.components();
        let to_components = to_path.components();
        
        let common_prefix = from_components.iter()
            .zip(to_components.iter())
            .take_while(|(a, b)| a == b)
            .count();
        
        let mut result = Vec::new();
        
        for _ in common_prefix..from_components.len() {
            result.push("..");
        }
        
        for component in &to_components[common_prefix..] {
            result.push(component.as_str());
        }
        
        if result.is_empty() {
            ".".to_string()
        } else {
            result.join(PATH_SEPARATOR_STR)
        }
    }
    
    pub fn absolute_path(path: &str, base: Option<&str>) -> String {
        let path_obj = Path::new(path);
        
        if path_obj.is_absolute() {
            return path_obj.normalize().to_string();
        }
        
        let base_path = match base {
            Some(base) => base,
            None => ".",
        };
        
        let base_obj = Path::new(base_path);
        base_obj.join(&path_obj).normalize().to_string()
    }
    
    pub fn canonicalize_path(path: &str) -> Result<String, i32> {
        let mut resolved = String::new();
        let mut components = Vec::new();
        
        let path = Path::new(path);
        
        if path.is_absolute() {
            resolved.push(PATH_SEPARATOR);
        }
        
        for component in path.components() {
            match component.as_str() {
                "." => continue,
                ".." => {
                    if let Some(last) = components.last() {
                        if last != ".." {
                            components.pop();
                        } else {
                            components.push(component.clone());
                        }
                    } else if !path.is_absolute() {
                        components.push(component.clone());
                    }
                },
                _ => components.push(component.clone()),
            }
        }
        
        Ok(components.join(PATH_SEPARATOR_STR))
    }
    
    pub fn split_path(path: &str) -> (Option<&str>, &str) {
        match path.rfind(PATH_SEPARATOR) {
            Some(pos) => {
                let dir = &path[..pos];
                let file = &path[pos + 1..];
                if dir.is_empty() {
                    (Some(PATH_SEPARATOR_STR), file)
                } else {
                    (Some(dir), file)
                }
            },
            None => (None, path),
        }
    }
    
    pub fn file_name(path: &str) -> Option<String> {
        Path::new(path).file_name().map(|s| s.to_string())
    }
    
    pub fn extension(path: &str) -> Option<String> {
        Path::new(path).extension().map(|s| s.to_string())
    }
    
    pub fn stem(path: &str) -> Option<String> {
        Path::new(path).file_stem().map(|s| s.to_string())
    }
    
    pub fn parent(path: &str) -> Option<String> {
        Path::new(path).parent().map(|p| p.to_string())
    }
}

/// 路径迭代器
pub struct PathIter<'a> {
    path: &'a Path,
    index: usize,
}

impl<'a> Iterator for PathIter<'a> {
    type Item = &'a str;
    
    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.path.components.len() {
            let component = self.path.components[self.index].as_str();
            self.index += 1;
            Some(component)
        } else {
            None
        }
    }
}

impl<'a> IntoIterator for &'a Path {
    type Item = &'a str;
    type IntoIter = PathIter<'a>;
    
    fn into_iter(self) -> Self::IntoIter {
        PathIter {
            path: self,
            index: 0,
        }
    }
}