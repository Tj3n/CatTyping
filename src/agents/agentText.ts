// The agent bubble's texts and icons. No DOM here.

// CatTyping's own bubble texts come from the backend (agents/mcp/, the DeepSeek and OpenCode plugins) in
// English, or in Simplified Chinese from plugins installed by older builds; show them in the UI
// language. Texts written by the agent itself pass through unchanged.
const TEXT_KEYS: Record<string, string> = {
  '写代码中…': 'writing_code',
  '处理任务中…': 'working',
  '执行任务中…': 'working',
  '继续处理中…': 'continuing',
  '运行命令中…': 'running_command',
  '阅读代码中…': 'reading_code',
  '查阅资料中…': 'researching',
  '查资料中…': 'researching',
  '搜索项目中…': 'searching_project',
  '协作处理中…': 'collaborating',
  '调度子任务中…': 'dispatching',
  '调用工具中…': 'using_tool',
  '执行工具中…': 'using_tool',
  '思考中…': 'thinking',
  '思考分析中…': 'thinking',
  '思考准备中…': 'thinking',
  '思考写代码中…': 'thinking_code',
  '整理结果中…': 'wrapping_up',
  '等你确认操作': 'waiting_ok',
  '等待你确认操作': 'waiting_ok',
  '等你确认审批': 'waiting_approval',
  '等你确认权限': 'waiting_permission',
  '有问题想问你': 'question',
  '任务完成！': 'done',
  '任务出错了': 'error',
  '工具执行出错': 'tool_failed',
  '工具执行失败': 'tool_failed',
  '已连接，待命中': 'connected',
  '达到上下文上限': 'context_limit',
  '重试中…': 'retrying',
  'Writing code…': 'writing_code',
  'Working on it…': 'working',
  'Continuing…': 'continuing',
  'Running a command…': 'running_command',
  'Running {name}…': 'running_name',
  'Running tests…': 'running_tests',
  'Building…': 'building',
  'Reading code…': 'reading_code',
  'Looking things up…': 'researching',
  'Searching the project…': 'searching_project',
  'Working with helpers…': 'collaborating',
  'Handing out subtasks…': 'dispatching',
  'Using a tool…': 'using_tool',
  'Thinking…': 'thinking',
  'Planning the code…': 'thinking_code',
  'Wrapping up…': 'wrapping_up',
  'Waiting for your OK': 'waiting_ok',
  'Waiting for your approval': 'waiting_approval',
  'Waiting for your permission': 'waiting_permission',
  'Has a question for you': 'question',
  'Done!': 'done',
  'Something went wrong': 'error',
  'A tool failed': 'tool_failed',
  'Connected, standing by': 'connected',
  'Context limit reached': 'context_limit',
  'Retrying…': 'retrying',
  'Updating the to-do list…': 'todo',
  'Using a skill…': 'skill',
  'Using an MCP tool…': 'mcp_tool',
  'Compacting context…': 'compacting',
  'A helper started': 'helper_started',
  'A helper finished': 'helper_finished',
  'API error': 'api_error',
  'Rate limit reached': 'rate_limit',
};

/** The `agent.*` string of one of the app's own texts. */
export function agentTextKey(text: string): string | undefined {
  return TEXT_KEYS[text];
}

export type BubbleTone = 'working' | 'thinking' | 'waiting' | 'done' | 'error' | 'info';

const TEXT_ICONS: Record<string, string> = {
  writing_code: '✏️',
  running_command: '💻',
  running_tests: '🧪',
  building: '🔨',
  reading_code: '📖',
  researching: '🌐',
  searching_project: '🔍',
  collaborating: '🤝',
  dispatching: '📤',
  using_tool: '🔧',
  continuing: '▶️',
  thinking_code: '📝',
  wrapping_up: '📦',
  question: '🙋',
  waiting_permission: '🔐',
  connected: '👋',
  retrying: '🔁',
  todo: '📋',
  skill: '✨',
  mcp_tool: '🧩',
  compacting: '🧹',
  helper_started: '🧑‍🤝‍🧑',
  helper_finished: '🧑‍🤝‍🧑',
  api_error: '⚠️',
  rate_limit: '⚠️',
};

/** By Rust's `tool_group`, for a text of the agent's own (DeepSeek shows its task). */
const TOOL_ICONS: Record<string, string> = {
  edit: TEXT_ICONS.writing_code,
  command: TEXT_ICONS.running_command,
  read: TEXT_ICONS.reading_code,
  search: TEXT_ICONS.searching_project,
  web: TEXT_ICONS.researching,
  todo: TEXT_ICONS.todo,
  skill: TEXT_ICONS.skill,
  mcp: TEXT_ICONS.mcp_tool,
  helper: TEXT_ICONS.collaborating,
  other: TEXT_ICONS.using_tool,
};

const TONE_ICONS: Record<BubbleTone, string> = {
  working: '⚙️',
  thinking: '🧠',
  waiting: '⏳',
  done: '✅',
  error: '❌',
  info: '🐾',
};

/** The bubble's icon: what the agent does, else its status. `text` is as it was reported, not translated. */
export function agentIcon(text: string, tone: BubbleTone, toolGroup?: string): string {
  const byTool = tone === 'working' && toolGroup ? TOOL_ICONS[toolGroup] : undefined;
  return TEXT_ICONS[TEXT_KEYS[text] ?? ''] ?? byTool ?? TONE_ICONS[tone];
}
