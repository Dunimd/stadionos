

# StadionOS

## 介绍
StadionOS 是一个开源操作系统项目，旨在提供一个稳定、高效且可定制的计算平台。本项目适用于希望深入了解操作系统开发以及对构建定制化系统感兴趣的开发者和爱好者。

## 系统特性
- **模块化设计**：支持灵活配置与扩展。
- **跨架构支持**：提供 ARM64 和 x86-64 的内核镜像。
- **丰富的库支持**：涵盖文件系统、内存管理、网络通信、字符串处理、数学运算、时间处理等功能。
- **用户管理**：提供用户创建、删除、权限修改等功能。
- **系统日志**：支持内核日志、系统日志、应用日志的记录与查询。

## 项目版本
- **内核版本**：Linux 6.10
- **支持架构**：ARM64、x86-64
- **文档版本**：1.0（与 LICENSE.Dynlic.md 一致）

## 使用组件

### libs
- **fs**：提供文件操作接口，包括 open, read, write, mkdir, stat 等。
- **malloc**：实现内存管理功能，包括 malloc, calloc, free, realloc。
- **math**：包含常用数学函数，如 sin, cos, sqrt, pow 等。
- **network**：支持网络编程接口，包括 socket, bind, connect, send, recv 等。
- **process**：提供进程控制接口，如 fork, exec, wait。
- **string**：实现常用字符串和内存处理函数，如 strcpy, strcmp, strlen, memcpy 等。
- **time**：支持时间与日期处理，包括 localtime, gmtime, mktime, strftime 等。

### onatu/server
- **Wayland 合成器**：使用 Qt 实现基于 QML 的合成器。
- **窗口管理**：支持客户端窗口管理与装饰。

### rust/usr
- **UID 生成**：提供用户 ID 生成服务。
- **SHA-256 哈希**：实现字符串的 SHA-256 加密。

### suroot
- **系统日志**：支持内核、系统、应用层级日志记录与检查。

### usr
- **用户数据库管理**：实现用户注册、登录、删除、修改信息等功能。
- **用户权限控制**：支持锁定与解锁用户账户。
- **物理资源管理**：与用户数据关联的物理资源操作。

## 贡献
欢迎任何对操作系统开发感兴趣的开发者参与本项目。您可以提交代码、改进文档、报告问题或提供测试反馈。

## 资源链接
- 项目主页：[StadionOS in Gitee](https://gitee.com/mf2022/stadionos.git)