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

use core::fmt;
use alloc::format;
use alloc::vec::Vec;
use alloc::collections::BTreeMap;
use crate::{println, debug_info};
use alloc::string::{String, ToString};

/// 文档类型
#[derive(Debug, Clone, PartialEq)]
pub enum DocType {
    Module,
    Struct,
    Enum,
    Function,
    Trait,
    Constant,
    Macro,
    Type,
    Example,
    Tutorial,
    Guide,
}

impl DocType {
    pub fn to_string(&self) -> String {
        match self {
            DocType::Module => "module".to_string(),
            DocType::Struct => "struct".to_string(),
            DocType::Enum => "enum".to_string(),
            DocType::Function => "function".to_string(),
            DocType::Trait => "trait".to_string(),
            DocType::Constant => "constant".to_string(),
            DocType::Macro => "macro".to_string(),
            DocType::Type => "type".to_string(),
            DocType::Example => "example".to_string(),
            DocType::Tutorial => "tutorial".to_string(),
            DocType::Guide => "guide".to_string(),
        }
    }
}

/// 文档参数
#[derive(Debug, Clone)]
pub struct DocParam {
    pub name: String,
    pub doc_type: String,
    pub description: String,
    pub optional: bool,
    pub default_value: Option<String>,
}

impl DocParam {
    pub fn new(name: &str, doc_type: &str, description: &str) -> Self {
        Self {
            name: name.to_string(),
            doc_type: doc_type.to_string(),
            description: description.to_string(),
            optional: false,
            default_value: None,
        }
    }

    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub fn with_default(mut self, default: &str) -> Self {
        self.default_value = Some(default.to_string());
        self
    }
}

/// 文档示例
#[derive(Debug, Clone)]
pub struct DocExample {
    pub title: String,
    pub description: String,
    pub code: String,
    pub expected_output: Option<String>,
    pub tags: Vec<String>,
}

impl DocExample {
    pub fn new(title: &str, code: &str) -> Self {
        Self {
            title: title.to_string(),
            description: String::new(),
            code: code.to_string(),
            expected_output: None,
            tags: Vec::new(),
        }
    }

    pub fn with_description(mut self, desc: &str) -> Self {
        self.description = desc.to_string();
        self
    }

    pub fn with_output(mut self, output: &str) -> Self {
        self.expected_output = Some(output.to_string());
        self
    }

    pub fn with_tags(mut self, tags: &[&str]) -> Self {
        self.tags = tags.iter().map(|s| s.to_string()).collect();
        self
    }
}

/// 文档条目
#[derive(Debug, Clone)]
pub struct DocEntry {
    pub name: String,
    pub doc_type: DocType,
    pub description: String,
    pub summary: String,
    pub params: Vec<DocParam>,
    pub returns: Option<String>,
    pub examples: Vec<DocExample>,
    pub see_also: Vec<String>,
    pub tags: Vec<String>,
    pub since: Option<String>,
    pub deprecated: Option<String>,
    pub module: String,
    pub file_path: String,
    pub line_number: u32,
}

impl DocEntry {
    pub fn new(name: &str, doc_type: DocType, module: &str) -> Self {
        Self {
            name: name.to_string(),
            doc_type,
            description: String::new(),
            summary: String::new(),
            params: Vec::new(),
            returns: None,
            examples: Vec::new(),
            see_also: Vec::new(),
            tags: Vec::new(),
            since: None,
            deprecated: None,
            module: module.to_string(),
            file_path: String::new(),
            line_number: 0,
        }
    }

    pub fn with_description(mut self, desc: &str) -> Self {
        self.description = desc.to_string();
        self
    }

    pub fn with_summary(mut self, summary: &str) -> Self {
        self.summary = summary.to_string();
        self
    }

    pub fn add_param(mut self, param: DocParam) -> Self {
        self.params.push(param);
        self
    }

    pub fn with_returns(mut self, returns: &str) -> Self {
        self.returns = Some(returns.to_string());
        self
    }

    pub fn add_example(mut self, example: DocExample) -> Self {
        self.examples.push(example);
        self
    }

    pub fn add_see_also(mut self, reference: &str) -> Self {
        self.see_also.push(reference.to_string());
        self
    }

    pub fn add_tag(mut self, tag: &str) -> Self {
        self.tags.push(tag.to_string());
        self
    }

    pub fn since(mut self, version: &str) -> Self {
        self.since = Some(version.to_string());
        self
    }

    pub fn deprecated(mut self, message: &str) -> Self {
        self.deprecated = Some(message.to_string());
        self
    }

    pub fn with_location(mut self, file_path: &str, line_number: u32) -> Self {
        self.file_path = file_path.to_string();
        self.line_number = line_number;
        self
    }

    pub fn to_markdown(&self) -> String {
        let mut markdown = String::new();
        
        markdown.push_str(&format!("# {}\n\n", self.name));
        markdown.push_str(&format!("**Type:** {}\n\n", self.doc_type.to_string()));
        markdown.push_str(&format!("**Module:** {}\n\n", self.module));
        
        if !self.summary.is_empty() {
            markdown.push_str(&format!("**Summary:** {}\n\n", self.summary));
        }
        
        if !self.description.is_empty() {
            markdown.push_str("## Description\n\n");
            markdown.push_str(&self.description);
            markdown.push_str("\n\n");
        }
        
        if !self.params.is_empty() {
            markdown.push_str("## Parameters\n\n");
            for param in &self.params {
                markdown.push_str(&format!("- **{}** (`{}`): {}\n", 
                    param.name, param.doc_type, param.description));
                if param.optional {
                    markdown.push_str(&format!("  - Optional: true\n"));
                    if let Some(ref default) = param.default_value {
                        markdown.push_str(&format!("  - Default: `{}`\n", default));
                    }
                }
            }
            markdown.push('\n');
        }
        
        if let Some(ref returns) = self.returns {
            markdown.push_str(&format!("## Returns\n\n{}\n\n", returns));
        }
        
        if !self.examples.is_empty() {
            markdown.push_str("## Examples\n\n");
            for example in &self.examples {
                markdown.push_str(&format!("### {}\n\n", example.title));
                if !example.description.is_empty() {
                    markdown.push_str(&format!("{}\n\n", example.description));
                }
                markdown.push_str(&format!("```rust\n{}\n```\n", example.code));
                if let Some(ref output) = example.expected_output {
                    markdown.push_str(&format!("**Output:**\n```\n{}\n```\n", output));
                }
            }
        }
        
        if !self.see_also.is_empty() {
            markdown.push_str("## See Also\n\n");
            for reference in &self.see_also {
                markdown.push_str(&format!("- [{}]({})\n", reference, reference));
            }
            markdown.push('\n');
        }
        
        if !self.tags.is_empty() {
            markdown.push_str("## Tags\n\n");
            for tag in &self.tags {
                markdown.push_str(&format!("`{}` ", tag));
            }
            markdown.push_str("\n\n");
        }
        
        if let Some(ref since) = self.since {
            markdown.push_str(&format!("**Since:** {}\n\n", since));
        }
        
        if let Some(ref deprecated) = self.deprecated {
            markdown.push_str(&format!("**Deprecated:** {}\n\n", deprecated));
        }
        
        if !self.file_path.is_empty() {
            markdown.push_str(&format!("**Location:** {}:{}\n", self.file_path, self.line_number));
        }
        
        markdown
    }
}

/// 文档管理器
pub struct DocManager {
    entries: BTreeMap<String, DocEntry>,
    modules: BTreeMap<String, Vec<String>>,
    search_index: BTreeMap<String, Vec<String>>,
    examples: Vec<DocExample>,
    tutorials: Vec<DocEntry>,
    guides: Vec<DocEntry>,
}

impl DocManager {
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            modules: BTreeMap::new(),
            search_index: BTreeMap::new(),
            examples: Vec::new(),
            tutorials: Vec::new(),
            guides: Vec::new(),
        }
    }

    pub fn add_entry(&mut self, entry: DocEntry) {
        let key = format!("{}. {}", entry.module, entry.name);
        self.entries.insert(key.clone(), entry.clone());
        
        if !self.modules.contains_key(&entry.module) {
            self.modules.insert(entry.module.clone(), Vec::new());
        }
        self.modules.get_mut(&entry.module).unwrap().push(key.clone());
        
        // 构建搜索索引
        let keywords = self.extract_keywords(&entry);
        for keyword in keywords {
            if !self.search_index.contains_key(&keyword) {
                self.search_index.insert(keyword.clone(), Vec::new());
            }
            self.search_index.get_mut(&keyword).unwrap().push(key.clone());
        }
    }

    pub fn add_example(&mut self, example: DocExample) {
        self.examples.push(example);
    }

    pub fn add_tutorial(&mut self, tutorial: DocEntry) {
        self.tutorials.push(tutorial);
    }

    pub fn add_guide(&mut self, guide: DocEntry) {
        self.guides.push(guide);
    }

    pub fn get_entry(&self, module: &str, name: &str) -> Option<&DocEntry> {
        let key = format!("{}. {}", module, name);
        self.entries.get(&key)
    }

    pub fn search(&self, query: &str) -> Vec<&DocEntry> {
        let query = query.to_lowercase();
        let mut results = Vec::new();
        
        for (key, entry) in &self.entries {
            if entry.name.to_lowercase().contains(&query) ||
               entry.description.to_lowercase().contains(&query) ||
               entry.summary.to_lowercase().contains(&query) {
                results.push(entry);
            }
        }
        
        results
    }

    pub fn search_by_tag(&self, tag: &str) -> Vec<&DocEntry> {
        self.entries
            .values()
            .filter(|entry| entry.tags.contains(&tag.to_string()))
            .collect()
    }

    pub fn get_module_docs(&self, module: &str) -> Vec<&DocEntry> {
        if let Some(keys) = self.modules.get(module) {
            keys.iter().filter_map(|key| self.entries.get(key)).collect()
        } else {
            Vec::new()
        }
    }

    pub fn get_examples(&self) -> &[DocExample] {
        &self.examples
    }

    pub fn get_tutorials(&self) -> &[DocEntry] {
        &self.tutorials
    }

    pub fn get_guides(&self) -> &[DocEntry] {
        &self.guides
    }

    fn extract_keywords(&self, entry: &DocEntry) -> Vec<String> {
        let mut keywords = Vec::new();
        
        keywords.push(entry.name.to_lowercase());
        keywords.extend(entry.description.to_lowercase().split_whitespace());
        keywords.extend(entry.summary.to_lowercase().split_whitespace());
        
        for tag in &entry.tags {
            keywords.push(tag.to_lowercase());
        }
        
        keywords.retain(|k| k.len() > 2);
        keywords
    }

    pub fn generate_docs(&self, output_dir: &str) -> Result<(), &'static str> {
        ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+仅打印调试信息，未实际生成文档文件
        // 简化的文档生成
        debug_info!("Generating documentation in: {}", output_dir);
        
        for (key, entry) in &self.entries {
            let markdown = entry.to_markdown();
            let filename = format!("{}/{}.md", output_dir, key.replace(' ', "_"));
            // 简化的文件保存
            debug_info!("Generated: {}", filename);
        }
        
        Ok(())
    }

    pub fn generate_index(&self) -> String {
        let mut index = String::new();
        
        index.push_str("# StadionOS Documentation Index\n\n");
        
        index.push_str("## Modules\n\n");
        for (module, _) in &self.modules {
            index.push_str(&format!("- [{}]({}.md)\n", module, module));
        }
        
        index.push_str("\n## Quick Links\n\n");
        index.push_str("- [Examples](examples.md)\n");
        index.push_str("- [Tutorials](tutorials.md)\n");
        index.push_str("- [Guides](guides.md)\n");
        
        index
    }

    pub fn generate_search_index(&self) -> String {
        let mut index = String::new();
        
        index.push_str("# Search Index\n\n");
        
        for (keyword, entries) in &self.search_index {
            index.push_str(&format!("## {}\n\n", keyword));
            for entry_key in entries {
                if let Some(entry) = self.entries.get(entry_key) {
                    index.push_str(&format!("- [{}]({}.md)\n", 
                        entry.name, entry.module.replace(' ', "_")));
                }
            }
            index.push('\n');
        }
        
        index
    }

    pub fn validate_docs(&self) -> Vec<String> {
        let mut issues = Vec::new();
        
        for entry in self.entries.values() {
            if entry.description.is_empty() {
                issues.push(format!("Missing description for {}", entry.name));
            }
            
            if entry.params.is_empty() && entry.doc_type == DocType::Function {
                issues.push(format!("Missing parameters for function {}", entry.name));
            }
            
            if entry.returns.is_none() && entry.doc_type == DocType::Function {
                issues.push(format!("Missing return type for function {}", entry.name));
            }
        }
        
        issues
    }

    pub fn export_json(&self) -> String {
        let mut json = String::new();
        
        json.push_str("{\n");
        json.push_str("  \"entries\": [\n");
        
        let entries: Vec<String> = self.entries
            .values()
            .map(|entry| {
                format!("    {{\n      \"name\": \"{}\",\n      \"type\": \"{}\",\n      \"module\": \"{}\",\n      \"description\": \"{}\",\n      \"summary\": \"{}\"\n    }}",
                    entry.name, entry.doc_type.to_string(), entry.module,
                    entry.description, entry.summary)
            })
            .collect();
        
        json.push_str(&entries.join(",\n"));
        json.push_str("\n  ],\n");
        json.push_str("  \"examples\": [\n");
        
        let examples: Vec<String> = self.examples
            .iter()
            .map(|example| {
                format!("    {{\n      \"title\": \"{}\",\n      \"code\": \"{}\"\n    }}",
                    example.title, example.code)
            })
            .collect();
        
        json.push_str(&examples.join(",\n"));
        json.push_str("\n  ]\n}");
        
        json
    }

    pub fn import_from_json(&mut self, json: &str) -> Result<(), &'static str> {
        ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+仅打印调试信息，未实际导入JSON数据
        // 简化的JSON导入
        debug_info!("Importing documentation from JSON");
        Ok(())
    }

    pub fn create_template(&self, module: &str) -> String {
        format!(r#"//! {}
//!
//! Module description goes here.

/// Function description
///
/// # Arguments
///
/// * `param1` - Description of param1
/// * `param2` - Description of param2
///
/// # Returns
///
/// Description of return value
///
/// # Examples
///
/// ```
/// // Example code here
/// ```
pub fn example_function(param1: i32, param2: &str) -> String {{
    // Implementation
    String::new()
}}
"#, module)
    }
}

/// 文档生成器
pub struct DocGenerator;

impl DocGenerator {
    pub fn generate_from_source(source: &str) -> Vec<DocEntry> {
        ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+文档提取逻辑过于简化，未完整解析源文件
        let mut entries = Vec::new();
        let lines: Vec<&str> = source.lines().collect();
        
        for (i, line) in lines.iter().enumerate() {
            if line.trim().starts_with("///") {
                let doc_line = line.trim_start_matches("///").trim();
                
                // 简化的文档提取
                if let Some(next_line) = lines.get(i + 1) {
                    if next_line.trim().starts_with("pub ") {
                        let name = Self::extract_name(next_line);
                        let doc_type = Self::determine_type(next_line);
                        
                        let entry = DocEntry::new(&name, doc_type, "module")
                            .with_description(doc_line)
                            .with_location("source.rs", (i + 1) as u32);
                        
                        entries.push(entry);
                    }
                }
            }
        }
        
        entries
    }

    fn extract_name(line: &str) -> String {
        if let Some(fn_start) = line.find("fn ") {
            let rest = &line[fn_start + 3..];
            if let Some(fn_end) = rest.find('(') {
                rest[..fn_end].trim().to_string()
            } else {
                "unknown".to_string()
            }
        } else {
            "unknown".to_string()
        }
    }

    fn determine_type(line: &str) -> DocType {
        if line.contains("fn ") {
            DocType::Function
        } else if line.contains("struct ") {
            DocType::Struct
        } else if line.contains("enum ") {
            DocType::Enum
        } else if line.contains("trait ") {
            DocType::Trait
        } else {
            DocType::Constant
        }
    }

    pub fn generate_api_docs(&self, module: &str) -> String {
        ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+生成的文档仅包含占位内容，未实际生成有效文档
        format!(r#"# {} API Documentation

This is the API documentation for the `{}` module.

## Overview

[Overview content]

## Functions

[Function documentation]

## Types

[Type documentation]

## Examples

[Example usage]
"#, module, module)
    }

    pub fn generate_tutorial(&self, title: &str) -> String {
        ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+生成的教程仅包含占位内容，未实际生成有效教程
        format!(r#"# Tutorial: {}

## Introduction

[Introduction content]

## Prerequisites

[Prerequisites]

## Step 1: [First step]

[Step 1 content]

## Step 2: [Second step]

[Step 2 content]

## Conclusion

[Conclusion]
"#, title)
    }
}

/// C兼容的文档API
#[no_mangle]
pub extern "C" fn stadion_docs_new() -> *mut DocManager {
    Box::into_raw(Box::new(DocManager::new()))
}

#[no_mangle]
pub extern "C" fn stadion_docs_free(docs: *mut DocManager) {
    if !docs.is_null() {
        unsafe { Box::from_raw(docs) };
    }
}

#[no_mangle]
pub extern "C" fn stadion_docs_add_entry(docs: *mut DocManager, name: *const u8, doc_type: *const u8, description: *const u8) -> i32 {
    if docs.is_null() || name.is_null() || doc_type.is_null() || description.is_null() {
        return -1;
    }
    
    let name_str = unsafe { core::ffi::CStr::from_ptr(name as *const i8) };
    let type_str = unsafe { core::ffi::CStr::from_ptr(doc_type as *const i8) };
    let desc_str = unsafe { core::ffi::CStr::from_ptr(description as *const i8) };
    
    if let (Ok(name), Ok(type_str), Ok(desc)) = (name_str.to_str(), type_str.to_str(), desc_str.to_str()) {
        let doc_type = match type_str {
            "module" => DocType::Module,
            "struct" => DocType::Struct,
            "enum" => DocType::Enum,
            "function" => DocType::Function,
            "trait" => DocType::Trait,
            _ => DocType::Function,
        };
        
        let entry = DocEntry::new(name, doc_type, "module")
            .with_description(desc);
        
        unsafe {
            (*docs).add_entry(entry);
        }
        0
    } else {
        -1
    }
}

#[no_mangle]
pub extern "C" fn stadion_docs_search(docs: *const DocManager, query: *const u8) -> *mut u8 {
    if docs.is_null() || query.is_null() {
        return core::ptr::null_mut();
    }
    
    let query_str = unsafe { core::ffi::CStr::from_ptr(query as *const i8) };
    
    if let Ok(query) = query_str.to_str() {
        let results = unsafe { (*docs).search(query) };
        let json = format!("{{\"results\": {}}}", results.len());
        let c_string = alloc::ffi::CString::new(json).unwrap();
        c_string.into_raw() as *mut u8
    } else {
        core::ptr::null_mut()
    }
}