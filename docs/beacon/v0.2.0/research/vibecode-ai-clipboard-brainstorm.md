# Brainstorm：v0.2.0 AI Vibecode Clipboard

## 主题

把 `mac-ai-agent-clipboard` 从“提示词剪贴板”升级为“**多工作流、多 skill、可填占位符、可快速复制闭环提示词的 AI Vibecode 本地工具**”。

核心问题：

> 用户不是缺一条 prompt，而是缺一套**稳定可复用、可快速填空、可针对不同仓库/不同 skill/不同团队约束生成闭环提示词**的工作流系统。

补充校正：

> Beacon + OMX 是当前作者的高频默认场景，但产品设计必须保持通用，不应被 Beacon / OMX 绑定死。
> Beacon / OMX / OMC / rolo-dev 在产品里应被视为“开发者个人示例 pack”，不是官方标准 pack。

---

## 一、用户维度

### 核心用户

1. **AI coding 重度用户**
   - 高频使用 Codex / Claude / Cursor / Gemini / 本地 agent
   - 每天反复切换不同 workflow prompt
   - 最怕 prompt 漂移、漏约束、忘回填交付物

2. **有团队工程规范的开发者 / 技术 PM**
   - 仓库里有 `AGENTS.md` / `docs/beacon` / 分支约束 / release 规范
   - 希望把“正确执行姿势”固化成模板，而不是靠记忆

3. **跨工具链用户**
   - 同时使用 Beacon / OMX / OMC / rolo-dev / 自定义 skill
   - 需要同一任务在不同 AI surface 下有稳定触发方式

4. **自定义工作流用户**
   - 不一定用 Beacon / OMX
   - 可能有自己的一套 slash command、CLI、团队规范、占位符字段
   - 希望把个人/团队工作流视觉化、模板化、分支化

5. **通用工作流用户**
   - 不关心 Beacon / OMX
   - 只想用通用的 feature delivery / bugfix / review / release 模板

### 潜在用户

- 独立开发者：希望沉淀个人 vibe coding SOP
- 咨询/外包团队：希望给每个客户仓库定制 prompt pack
- 非研发用户：产品/运营也想用结构化 prompt 驱动 AI 输出

### 排斥用户

- 只偶尔复制一两句 prompt 的轻度用户
- 不需要模板、不在乎流程一致性的用户

---

## 二、场景维度

### 高频场景

1. **需求到实现闭环**
   - Beacon 物料已存在
   - 需要一键得到“OMX team 实施 + 验证 + 回填 Beacon”提示词

2. **Bugfix 闭环**
   - 工单 + triage + 修复 + 本地验证 + 发布回写

3. **多仓库/多服务联调**
   - 例如 rolo 中 marketing/order/report/debuglab 等联动场景

4. **个人定制工作流**
   - 用户想保存“我的 Rails 修复闭环”“我的 PR review 闭环”“我的 release checklist 闭环”

5. **可视化理解复杂闭环**
   - 用户不是只想看 prompt 列表
   - 用户还想看：这个 workflow 有几步、哪里分叉、哪个是推荐主线

### 连续场景

- 使用前：用户先定位到仓库 / 需求文档 / ticket
- 使用中：选择 workflow 模板 -> 填关键占位符 -> 预览 -> 复制
- 使用后：粘贴到 AI chat / shell 执行 -> 将执行结果再沉淀回模板或变体

### 关键触发

- “这个需求我以前做过类似流程”
- “我不想重新手写长 prompt”
- “这个仓库规则很多，不能漏 branch / docs / gate / release”

---

## 三、业务维度

### 产品价值方向

1. **Prompt Template Library**
   - 多工作流模板
   - 多工具链模板
   - 可收藏、可搜索、可分类

2. **Workflow Bundle**
   - 一条模板不够，用户需要一个闭环包
   - 例如：`preflight` / `plan` / `implement` / `closure`

3. **Placeholder Fill Engine**
   - 模板中的关键变量可在复制前填写
   - 避免手工编辑 prompt 造成误改

4. **User Customization**
   - 支持个人/团队自定义模板包
   - 支持按仓库、服务、语言、skill 定制

5. **Visual Workflow**
   - 让复杂闭环从“长 prompt 文本”变成“可看懂的流程图/分支图”
   - 提升复用与教学价值

6. **官方建议 pack**
   - 产品应先内置一组通用建议 pack
   - 个人 pack 作为示例内容存在

### 潜在商业化方向

- 免费：基础模板库 + 本地填空复制
- Pro：模板包管理、变量 schema、导入导出、团队模板分发
- Team：共享模板规范、仓库级 profile、审核与版本治理

### 差异化机会

不是“提示词笔记本”，而是：

> **AI workflow clipboard / prompt compiler / local prompt ops tool**

---

## 四、技术维度

### 新增核心技术能力

1. **模板 DSL / Placeholder Schema**
   - 支持 `{{feature_name}}`、`{{repo_path}}`、`{{prd_path}}` 这类变量
   - 每个变量有类型、默认值、校验规则、说明

2. **多段工作流模板**
   - 一条模板可能包含多个 step
   - 支持单条复制、按步骤复制、整包复制

3. **渲染与校验管线**
   - 解析模板 -> 识别占位符 -> 收集用户输入 -> 校验 -> 预览 -> 输出最终 prompt

4. **上下文补全**
   - 可从当前仓库 / 当前 profile 自动带入默认值
   - 如 repo path、当前 branch、服务名、版本号

5. **模板版本化**
   - 模板来源：内置 / 用户自定义 / 导入包
   - 支持 catalog 版本管理

6. **分支工作流建模**
   - workflow 不一定是线性的
   - 需要支持条件分支、可选步骤、收口节点

### 技术挑战

- 占位符 schema 设计不能太复杂
- 模板渲染要稳定，不把 markdown / shell / chat prompt 弄坏
- 多 step bundle 的 UX 容易失控
- 需要兼容不同风格的 trigger：`beacon` / `omx` / `$skill` / `/slash`

---

## 五、体验维度

### 最关键体验

1. **复制前填空必须轻量**
   - 像快速表单，不像复杂后台

2. **模板选择必须快**
   - 搜索、最近使用、收藏、按 workflow 分类

3. **预览必须可信**
   - 用户必须看到最终会复制出去的 prompt

4. **多 step 不能迷路**
   - 明确告诉用户：这是 preflight / implement / closure 的哪个阶段

5. **自定义不应破坏系统模板**
   - 内置模板与用户模板要清晰隔离

6. **可视化必须帮助理解，而不是制造复杂度**
   - 分支排版要清楚主线/支线/终点
   - 不要求一上来做复杂拖拽编辑器

### 推荐体验模型

- 左侧：模板分类 / workflow pack / profile
- 中间：模板列表与说明
- 右侧：占位符表单 + rendered preview + copy actions

可视化 workflow 形态建议：

- 阅读态优先：节点 + 连线 + 分支标签
- 主线垂直或横向排列
- 支线偏移展示
- 当前 step / 推荐下一步高亮

---

## 六、价值维度

### 核心价值排序

1. **功能价值**
   - 把长 prompt 组织成本降到最低

2. **效率价值**
   - 把“从想法到稳定 prompt”从 5~10 分钟缩短到 30 秒内

3. **治理价值**
   - 让 prompt 不再漂移，能承载仓库规范与 skill 触发规范

4. **复用价值**
   - 一个用户能沉淀自己的 workflow pack
   - 团队能沉淀自己的交付流程 pack

4.1 **通用性价值**
   - 不依赖特定 skill 生态也能使用
   - 让产品从“作者个人工具”升级成“可泛化的软件”

5. **品牌价值**
   - 形成“AI vibe coding 的本地工作台”心智

---

## 七、风险维度

| 风险 | 概率 | 影响 | 应对 |
|---|---|---:|---|
| 模板过多导致选择困难 | 中 | 高 | 引入 workflow pack、收藏、最近使用、推荐模板 |
| 占位符过多导致表单复杂 | 高 | 高 | 只保留关键变量；支持默认值与自动推断 |
| 模板语法不统一 | 高 | 高 | 建立统一 schema 与 lint 规则 |
| 不同仓库差异太大 | 中 | 高 | 引入 profile / project pack / import-export |
| 用户手工改 prompt 导致漂移 | 高 | 中 | 预览 + 只读系统模板 + “另存为我的模板” |
| 想做太全，产品过重 | 高 | 高 | 分阶段：先模板 + 占位符 + bundle，再做 profile 与团队化 |

---

## 八、从发散到收敛：推荐 v0.2.0 范围

### Must

1. **工作流模板包（Workflow Bundles）**
   - 支持一个功能对应多个步骤模板
   - 例如：preflight / planning / implementation / closure

2. **占位符与复制前填空**
   - 模板支持声明关键变量
   - 复制前可填写并预览

3. **模板渲染预览**
   - 明确显示最终输出文本

4. **多工具链分类**
   - Beacon / OMX / OMC / rolo-dev / custom

5. **系统模板 + 用户模板双层模型**
   - 系统模板只读
   - 用户可另存为自己的变体

6. **通用 toolchain 模型**
- 官方内置应优先是通用建议 pack
- Beacon / OMX / OMC / rolo-dev 只是开发者个人示例 pack
- custom workflow / custom trigger 需要是一等能力

### Should

7. **可视化 workflow 阅读态**
   - 支持主线 / 支线 / 收口节点的阅读排版
   - 能辅助用户理解闭环

8. **Project Profile**
   - 针对不同仓库保存默认变量

9. **Template Import / Export**
   - 支持分享和迁移模板包

10. **模板 lint / 稳定性检查**
   - 检查缺失变量、非法 trigger、不可复制命令

### Could

11. **Prompt chain runner 辅助视图**
   - 不自动执行，但可按步骤提示用户下一步复制什么

12. **团队模板包**
   - 后续版本支持共享

13. **可视化 workflow 编辑器**
   - 拖拽节点
   - 手工编排分支
   - 自定义主线与推荐路径

---

## 九、产品定位收敛

### 新定位

`mac-ai-agent-clipboard` 不只是“剪贴板历史工具”，而应该升级为：

> **本地优先的 AI Vibecode Workflow Clipboard**

### 一句话定义

> 一个支持多 skill、多工作流、多阶段闭环模板、占位符填空和个性化定制的本地 AI 提示词工作台。
