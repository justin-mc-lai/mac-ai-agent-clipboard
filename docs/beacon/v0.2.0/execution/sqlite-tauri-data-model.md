# SQLite / Tauri 数据模型落地方案：AI Vibecode Workflow Clipboard（v0.2.0）

## 1. 架构原则

继续保持 v0.1.0 的总体方向：

- **Rust**：数据模型、SQLite、渲染逻辑、模板变量处理
- **Tauri**：command bridge、window / tray / lifecycle
- **TypeScript UI**：列表、表单、preview、workflow 阅读态

v0.2.0 的新增点不是换技术栈，而是扩展本地模型。

---

## 2. 模块职责建议

### Rust / `service.rs`
新增职责：
- workflow bundle CRUD
- step CRUD
- variable schema CRUD
- rendered prompt 生成
- preview 校验
- built-in bundle seed

### Rust / `models.rs`
新增结构体：
- TemplateBundle
- TemplateStep
- TemplateVariable
- TemplateProfile
- RenderRequest / RenderResult

### Frontend / `main.ts`
新增职责：
- bundle 列表渲染
- step detail 渲染
- fill panel 状态管理
- preview 更新
- workflow 阅读态切换

---

## 3. SQLite 表设计

### 3.1 template_bundles

```sql
CREATE TABLE template_bundles (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  category_id TEXT,
  toolchain TEXT NOT NULL,
  tags_json TEXT NOT NULL DEFAULT '[]',
  source TEXT NOT NULL CHECK (source IN ('built_in', 'user')),
  source_bundle_id TEXT,
  favorite INTEGER NOT NULL DEFAULT 0,
  is_hidden INTEGER NOT NULL DEFAULT 0,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
```

说明：
- `source_bundle_id` 用于用户变体追溯来源

### 3.2 template_steps

```sql
CREATE TABLE template_steps (
  id TEXT PRIMARY KEY,
  bundle_id TEXT NOT NULL,
  step_key TEXT NOT NULL,
  title TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  prompt_body TEXT NOT NULL,
  prompt_render_mode TEXT NOT NULL DEFAULT 'mixed',
  trigger_type TEXT NOT NULL DEFAULT 'chat',
  copy_mode TEXT NOT NULL DEFAULT 'single',
  recommended_order INTEGER NOT NULL DEFAULT 0,
  parent_step_id TEXT,
  branch_key TEXT,
  branch_label TEXT,
  next_steps_json TEXT NOT NULL DEFAULT '[]',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  FOREIGN KEY(bundle_id) REFERENCES template_bundles(id) ON DELETE CASCADE
);
```

说明：
- `parent_step_id + branch_key + next_steps_json` 支撑 workflow 分支表达
- `recommended_order` 支撑主线排序

### 3.3 template_variables

```sql
CREATE TABLE template_variables (
  id TEXT PRIMARY KEY,
  step_id TEXT NOT NULL,
  variable_key TEXT NOT NULL,
  label TEXT NOT NULL,
  type TEXT NOT NULL CHECK (type IN ('text', 'textarea', 'path', 'enum', 'boolean')),
  required INTEGER NOT NULL DEFAULT 0,
  default_value TEXT NOT NULL DEFAULT '',
  options_json TEXT NOT NULL DEFAULT '[]',
  help_text TEXT NOT NULL DEFAULT '',
  example TEXT NOT NULL DEFAULT '',
  validation_rule TEXT NOT NULL DEFAULT '',
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  FOREIGN KEY(step_id) REFERENCES template_steps(id) ON DELETE CASCADE
);
```

### 3.4 template_profiles

```sql
CREATE TABLE template_profiles (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  scope TEXT NOT NULL CHECK (scope IN ('global', 'project')),
  repo_path TEXT NOT NULL DEFAULT '',
  defaults_json TEXT NOT NULL DEFAULT '{}',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
```

### 3.5 rendered_history

```sql
CREATE TABLE rendered_history (
  id TEXT PRIMARY KEY,
  bundle_id TEXT,
  step_id TEXT,
  profile_id TEXT,
  variables_json TEXT NOT NULL DEFAULT '{}',
  rendered_body TEXT NOT NULL,
  copied_at TEXT NOT NULL,
  FOREIGN KEY(bundle_id) REFERENCES template_bundles(id) ON DELETE SET NULL,
  FOREIGN KEY(step_id) REFERENCES template_steps(id) ON DELETE SET NULL,
  FOREIGN KEY(profile_id) REFERENCES template_profiles(id) ON DELETE SET NULL
);
```

作用：
- 记录最近复制的最终渲染结果
- 用于 Recently Used / 最近变量回填

---

## 4. Tauri Commands 建议

新增 commands：

- `list_bundles`
- `get_bundle_detail`
- `list_steps_by_bundle`
- `list_variables_by_step`
- `render_step_prompt`
- `copy_rendered_step_prompt`
- `save_bundle_variant`
- `update_user_bundle`
- `create_profile`
- `update_profile`
- `list_profiles`
- `get_recent_rendered_history`

其中：

### `render_step_prompt`
输入：
- `step_id`
- `variables_json`
- `profile_id?`

输出：
- `rendered_body`
- `missing_required[]`
- `warnings[]`
- `resolved_variables{}`

### `copy_rendered_step_prompt`
输入：
- `step_id`
- `variables_json`
- `profile_id?`

行为：
- 先 render
- 通过校验后写系统剪贴板
- 写入 `rendered_history`

---

## 5. Render Engine 建议

模板渲染首版建议使用简单规则：

- 变量格式：`{{variable_key}}`
- 只做字符串替换
- 不支持逻辑语法
- 不支持循环语法

替换流程：
1. 收集 step 变量定义
2. 合并 profile 默认值 + 用户输入
3. 检查 required
4. 生成 rendered body
5. 返回 preview

这样最稳。

---

## 6. Built-in Seed 策略

v0.2.0 需要从“prompt seed”升级到“bundle seed”：

- 系统内置 bundle
- 每个 bundle 下多 step
- 每个 step 带 variable schema

所以 seed 不应只继续使用单条 prompt 常量，而应升级成：
- bundle seeds
- step seeds
- variable seeds

建议后续由 `user-prompts/catalog` 演化出 bundle 级快照，再导入 Rust。

---

## 7. UI 与存储交互原则

- UI 不直接操作字符串替换逻辑
- 所有 render / validate 逻辑尽量放 Rust
- TS 只管：
  - 表单状态
  - preview 展示
  - copy action 触发

这样更稳定，也更方便后续引入 lint 和导出。

---

## 8. 迁移建议

v0.1.0 已有：
- categories
- prompts
- clipboard_history
- app_settings

v0.2.0 建议：
- 保留旧模型，继续支持“普通 prompt”模式
- 新增 bundle / step / variable / profile / rendered_history 表
- 逐步把内置工作流迁移为 bundle 模型

也就是说：

> v0.2.0 不需要推翻 v0.1.0，而是在其上增加 workflow layer。

