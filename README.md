# 概述

Xtool 支持如下的功能:

1. base64 的解码和编码,支持字符串,支持文件整个内容,无论什么文件
2. 提供 time 系列的工具
3. 提供 json 工具
4. 支持数字的各种进制的转换
5. 提供 proto 工具，用于解析 protobuf 二进制数据

所有功能暂时先支持命令行,后续支持 web 接口 api

## 安装

```bash
cargo install xtool
```

## 使用说明

### Base64 功能

XTool 提供了完整的 Base64 编码和解码功能，支持字符串和文件处理。

#### 字符串编码/解码

```bash
# 编码字符串
xtool base64 -e "hello world"
# 输出: aGVsbG8gd29ybGQ=

# 解码 Base64 字符串
xtool base64 -d "aGVsbG8gd29ybGQ="
# 输出: hello world
```

#### 文件编码/解码

```bash
# 编码文件内容
xtool base64 /path/to/file.txt
# 将分块处理大文件并输出 Base64 编码结果
```

### Time 工具

提供多种时间格式之间的转换功能。

#### 时间戳转换

```bash
# 秒级时间戳转可读时间
xtool time -s 1700000000

# 毫秒级时间戳转可读时间
xtool time -m 1700000000000

# 可读时间转秒级时间戳
xtool time --ts "2025-12-19 15:12:14"

# 可读时间转毫秒级时间戳
xtool time --tm "2025-12-19 15:12:14"
```

#### 当前时间获取

```bash
# 获取当前时间的所有格式
xtool time
# 输出示例: 2024-07-18 10:30:45.123456789 +08:00 1700000000123 1700000000
```

### JSON 工具

提供 JSON 数据的美化、压缩等功能。

#### JSON 美化

```bash
# 美化 JSON 字符串
xtool json -p '{"name":"test","value":123}'
# 或者
xtool json --pretty '{"name":"test","value":123}'

# 美化 JSON 文件
xtool json --pf /path/to/input.json
```

#### JSON 压缩

```bash
# 压缩 JSON 字符串
xtool json -c '{"name": "test","value": 123}'
# 或者
xtool json --compact '{"name": "test","value": 123}'

# 压缩 JSON 文件
xtool json --cf /path/to/input.json
```

### Proto 工具

提供 Protobuf 二进制数据解析功能，支持多种输入格式和 wire format 解析。

#### 从十六进制字符串解析

```bash
# 解析十六进制字符串
xtool proto -x "089601"
# 或者
xtool proto --hex "089601"
```

#### 从 Base64 字符串解析

```bash
# 解析 Base64 编码的 protobuf 数据
xtool proto -b "CWGd"
# 或者
xtool proto --base64 "CWGd"
```

#### 从文件解析

```bash
# 从十六进制文件解析
xtool proto --hf /path/to/hex.txt

# 从 Base64 文件解析
xtool proto --bf /path/to/base64.txt

# 直接从二进制文件解析
xtool proto -f /path/to/proto.bin
# 或者
xtool proto --file /path/to/proto.bin
```

#### 仅显示十六进制数据

```bash
# 不解析，仅显示十六进制格式
xtool proto -x "089601" --show-hex
```

#### Wire Format 支持

Proto 工具支持解析所有 protobuf wire format 类型：

- **Varint** (type 0): 变长整数编码
- **64-bit** (type 1): 固定 64 位值（double）
- **Length-delimited** (type 2): 长度前缀的值（字符串、嵌套消息、重复字段等）
- **32-bit** (type 5): 固定 32 位值（float）

解析结果以 JSON 格式输出，包含字段号、wire 类型和解析后的值。

## 帮助信息

```bash
# 显示所有命令的帮助信息
xtool --help

# 显示特定命令的帮助信息
xtool [command] --help

# 显示 Base64 命令帮助
xtool base64 --help

# 显示 Time 命令帮助
xtool time --help

# 显示 JSON 命令帮助
xtool json --help

# 显示 Proto 命令帮助
xtool proto --help
```

## 后续准备添加的特性

1. 增加yaml,json,xml的转换功能
2. 增加Kafka,RocketMQ的消息转移功能,也就是从一个Topic转移到其他的Topic上的功能实现
