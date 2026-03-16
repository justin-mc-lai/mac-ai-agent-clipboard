# Acceptance Sign-off：AI 工作流提示词剪贴板（v0.2.1）

## 当前状态

- [x] 主工作台保留 3 个主 Tab：最近使用 / 分类提示词 / 提示词工作流
- [x] 分类提示词继续作为完整 prompt 资产，并支持直接复制
- [x] 提示词工作流支持从分类提示词快速创建 workflow
- [x] workflow step 支持引用完整提示词，并支持 draft / saved
- [x] 工作流详情页支持 fill-before-copy 与 preview
- [x] 中文优先主工作台壳层已实现
- [x] 官方通用 pack 与个人示例 pack 已区分
- [x] v0.2.1 合同测试通过
- [x] `pnpm test` 通过
- [x] `bash scripts/verify-v021.sh` 通过
- [x] `pnpm tauri build` 通过
- [x] 旧数据库迁移兼容 bug 已修复
- [x] v0.2.1 打包产物已生成

## 验收备注（2026-03-16）

- 版本统一：
  - `package.json` → `0.2.1`
  - `src-tauri/Cargo.toml` → `0.2.1`
  - `src-tauri/tauri.conf.json` → `0.2.1`
- 迁移修复：
  - 旧库缺少 `source_prompt_id` / `prompt_source_mode` 时，不再因为索引创建顺序崩溃
  - 引用旧 built-in 提示词的用户副本不再触发启动时外键删除失败
- 验证摘要：
  - `pnpm test` → PASS
  - `cargo test --manifest-path src-tauri/Cargo.toml` → PASS
  - `bash scripts/verify-v021.sh` → PASS
  - `pnpm tauri build` → PASS
  - release binary against existing db → PASS

## Sign-off

- Product：本地设计/功能验收完成
- Engineering：本地实现验收完成
- QA：本地验证链完成

