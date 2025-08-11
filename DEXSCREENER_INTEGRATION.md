# DexScreener API 集成使用说明

## 概述

本项目已集成 DexScreener API，可以动态获取交易对信息并自动生成 MintConfig 配置，无需手动维护配置文件中的代币池列表。

## 功能特性

### 1. 动态配置生成
- 从 `all_pairs.json` 文件读取交易对列表
- 通过 DexScreener API 查询交易对的价格变化和交易量
- 根据设定的筛选条件过滤交易对
- 自动获取符合条件代币的所有流动性池
- 生成完整的 MintConfig 配置

### 2. 支持的 DEX 平台
- **Raydium**: V4 AMM、Constant Product、CLMM
- **Meteora**: DLMM、Dynamic AMM、DAMM V2
- **Pump.fun**: Pump pools
- **Orca**: Whirlpool
- **SolFi**: SolFi pools
- **Vertigo**: Vertigo pools

### 3. 智能池分类
根据 DexScreener 返回的 `dexId` 和 `labels` 自动分类：
- `raydium` + `CLMM` → `raydium_clmm_pool_list`
- `raydium` + `CP` → `raydium_cp_pool_list`
- `raydium` (默认) → `raydium_pool_list`
- `meteora` + `DLMM` → `meteora_dlmm_pool_list`
- `meteora` + `DYN2` → `meteora_damm_v2_pool_list`
- `meteora` (默认) → `meteora_damm_pool_list`
- 其他平台按 `dexId` 分类

## 使用方法

### 1. 准备配置文件

创建基础配置文件（不需要包含 `mint_config_list`）：

```toml
[bot]
compute_unit_limit = 1400000

[routing]
mint_config_list = []  # 将被动态生成

[rpc]
url = "https://api.mainnet-beta.solana.com"

[wallet]
private_key = "$WALLET_PRIVATE_KEY"
```

### 2. 准备交易对文件

创建 `all_pairs.json` 文件，包含要监控的交易对：

```json
[
    "BOSS/SOL",
    "Ani/SOL",
    "BONK/SOL",
    "JUP/SOL",
    "RAY/SOL"
]
```

### 3. 运行程序

#### 基本用法
```bash
# 使用默认参数
cargo run -- --config config.toml

# 指定交易对文件
cargo run -- --config config.toml --pairs my_pairs.json
```

#### 高级用法
```bash
# 自定义筛选条件
cargo run -- \
  --config config.toml \
  --pairs all_pairs.json \
  --min-price-change 50.0 \
  --min-volume 500000.0
```

### 4. 命令行参数

| 参数 | 短参数 | 默认值 | 说明 |
|------|--------|--------|------|
| `--config` | `-c` | `config.toml` | 配置文件路径 |
| `--pairs` | `-p` | `all_pairs.json` | 交易对文件路径 |
| `--min-price-change` | - | `100.0` | 最小价格变化百分比 |
| `--min-volume` | - | `1000000.0` | 最小24小时交易量（美元） |

### 5. 环境变量设置

如果需要使用代理访问 DexScreener API：

```bash
export https_proxy=http://127.0.0.1:7890
export http_proxy=http://127.0.0.1:7890
export all_proxy=socks5://127.0.0.1:7890
```

设置钱包私钥：

```bash
export WALLET_PRIVATE_KEY="your_base58_encoded_private_key"
```

## API 调用流程

1. **读取交易对列表**: 从 `all_pairs.json` 读取要监控的交易对
2. **搜索交易对**: 调用 `/latest/dex/search` API 搜索每个交易对
3. **筛选交易对**: 根据价格变化和交易量条件筛选
4. **获取代币池**: 对符合条件的代币调用 `/token-pairs/v1/{chainId}/{tokenAddress}` 获取所有池
5. **生成配置**: 将池信息按 DEX 类型分类生成 MintConfig

## 筛选条件说明

### 价格变化筛选
- 基于24小时价格变化百分比
- 默认值：100%（即价格上涨100%以上）
- 可通过 `--min-price-change` 参数调整

### 交易量筛选
- 基于24小时交易量（美元）
- 默认值：1,000,000美元
- 可通过 `--min-volume` 参数调整

## 测试功能

可以使用独立的测试程序验证 DexScreener API 功能：

```bash
# 运行测试程序
RUST_LOG=info cargo run --bin test_dexscreener
```

## 注意事项

1. **网络连接**: 确保能够访问 DexScreener API（可能需要代理）
2. **API 限制**: DexScreener API 可能有速率限制，程序会自动处理
3. **数据实时性**: 配置在程序启动时生成，运行期间不会自动更新
4. **错误处理**: 如果某个交易对查询失败，程序会继续处理其他交易对
5. **日志输出**: 使用 `RUST_LOG=info` 查看详细的处理过程

## 示例输出

```
2025-08-11T03:52:55.830836Z  INFO solana_onchain_arbitrage_bot::dexscreener: Loading trading pairs from: ./all_pairs.json
2025-08-11T03:52:55.830879Z  INFO solana_onchain_arbitrage_bot::dexscreener: Processing trading pair: BONK/SOL
2025-08-11T03:52:55.960502Z  INFO solana_onchain_arbitrage_bot::dexscreener: Fetching additional pools for token: DezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB263
2025-08-11T03:52:55.960529Z  INFO solana_onchain_arbitrage_bot::dexscreener: Generated MintConfig for token: DezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB263
2025-08-11T03:52:56.648277Z  INFO solana_onchain_arbitrage_bot::config: Configuration loaded successfully with 5 token configurations
```

## 故障排除

### 常见问题

1. **网络连接错误**
   - 检查网络连接
   - 确认代理设置正确
   - 验证 DexScreener API 可访问性

2. **没有找到符合条件的交易对**
   - 降低筛选条件（减小 `min-price-change` 和 `min-volume`）
   - 检查 `all_pairs.json` 文件格式
   - 确认交易对名称正确

3. **配置文件错误**
   - 检查 TOML 文件格式
   - 确认必要的配置项存在
   - 验证环境变量设置

### 调试模式

使用更详细的日志级别进行调试：

```bash
RUST_LOG=debug cargo run -- --config config.toml
```