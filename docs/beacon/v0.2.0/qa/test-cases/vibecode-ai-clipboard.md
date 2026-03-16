# Test Cases：AI Vibecode Workflow Clipboard（v0.2.0）

## Core Scenarios

- TC-001 用户可以看到 workflow bundle 列表
- TC-002 打开 bundle 后，可以看到多个 step 模板
- TC-003 点击某个 step 时，可查看模板正文、说明与适用场景
- TC-004 模板中存在占位符时，复制前会弹出填写界面
- TC-005 占位符支持 text / textarea / path / enum / boolean 五种类型
- TC-006 必填占位符未填写时，不能直接复制最终模板
- TC-007 占位符填写后，rendered preview 正确显示替换结果
- TC-008 点击复制后，系统剪贴板中的文本与 preview 完全一致
- TC-009 系统模板不能被用户直接改写
- TC-010 用户可以把系统模板另存为用户模板并继续编辑
- TC-011 用户模板编辑后，不影响原系统模板
- TC-012 bundle 支持按 step 单独复制
- TC-013 模板可按通用 toolchain / workflow / custom 分类检索
- TC-014 模板可按 workflow / bundle / bugfix / release / review 等标签检索
- TC-015 最近使用可记录最近复制的 bundle / step
- TC-016 产品保持 local-first，不依赖远端服务完成模板渲染和复制
- TC-017 v0.2.0 不直接执行 shell / AI 命令
- TC-018 rendered preview 能保留 markdown、shell、slash command 的结构稳定性
- TC-019 用户可以在 30 秒内完成“选模板 -> 填变量 -> 复制”主要流程
- TC-020 用户能明确识别当前模板来源是 built_in 还是 user_defined
- TC-021 用户可以创建 custom toolchain / workflow 分类，而不被限制为官方默认建议 pack
- TC-022 workflow step 数据可表达主线与支线关系，读取时不丢失分支信息
- TC-023 可视化 workflow 阅读视图中，用户能看懂主线、支线与收口结构
- TC-024 产品可预置一组通用建议 pack（如 feature delivery / bugfix / review / release），且这些 pack 可正常浏览与复制
- TC-025 开发者个人 pack（如 Beacon / OMX / OMC / rolo-dev）可以作为示例存在，但不应被系统强制当作官方中心导航

## Edge Cases

- TC-026 占位符默认值存在时，界面应正确预填
- TC-027 enum 占位符切换选项后，preview 实时更新
- TC-028 path 类型占位符包含空格时，最终复制文本不应损坏结构
- TC-029 模板中多个同名变量引用时，应保持替换一致
- TC-030 取消填写时，不应污染原模板内容
- TC-031 用户模板删除后，不影响系统模板与历史 bundle 记录
- TC-032 分支步骤缺失目标节点时，界面应给出结构异常提示，而不是静默错误
