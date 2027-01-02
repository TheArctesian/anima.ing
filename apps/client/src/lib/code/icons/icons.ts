import CopilotMark from './CopilotMark.svelte';
import OpencodeMark from './OpencodeMark.svelte';
import GrokMark from './GrokMark.svelte';
import AlarmClock from '@lucide/svelte/icons/alarm-clock';
import AlarmClockOff from '@lucide/svelte/icons/alarm-clock-off';
import ArrowDown from '@lucide/svelte/icons/arrow-down';
import ArrowRightLeft from '@lucide/svelte/icons/arrow-right-left';
import ArrowUp from '@lucide/svelte/icons/arrow-up';
import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
import Bot from '@lucide/svelte/icons/bot';
import Brain from '@lucide/svelte/icons/brain';
import Bug from '@lucide/svelte/icons/bug';
import Cable from '@lucide/svelte/icons/cable';
import CalendarClock from '@lucide/svelte/icons/calendar-clock';
import ChartNoAxesColumn from '@lucide/svelte/icons/chart-no-axes-column';
import Check from '@lucide/svelte/icons/check';
import ChevronDown from '@lucide/svelte/icons/chevron-down';
import ChevronLeft from '@lucide/svelte/icons/chevron-left';
import ChevronRight from '@lucide/svelte/icons/chevron-right';
import ChevronUp from '@lucide/svelte/icons/chevron-up';
import ChevronsDownUp from '@lucide/svelte/icons/chevrons-down-up';
import ChevronsUpDown from '@lucide/svelte/icons/chevrons-up-down';
import CircleAlert from '@lucide/svelte/icons/circle-alert';
import CircleCheck from '@lucide/svelte/icons/circle-check';
import CircleDashed from '@lucide/svelte/icons/circle-dashed';
import CircleDot from '@lucide/svelte/icons/circle-dot';
import CircleDotDashed from '@lucide/svelte/icons/circle-dot-dashed';
import Clock from '@lucide/svelte/icons/clock';
import Cloud from '@lucide/svelte/icons/cloud';
import CodeXml from '@lucide/svelte/icons/code-xml';
import Copy from '@lucide/svelte/icons/copy';
import CornerLeftUp from '@lucide/svelte/icons/corner-left-up';
import CornerUpRight from '@lucide/svelte/icons/corner-up-right';
import Download from '@lucide/svelte/icons/download';
import Ellipsis from '@lucide/svelte/icons/ellipsis';
import ExternalLink from '@lucide/svelte/icons/external-link';
import Eye from '@lucide/svelte/icons/eye';
import EyeOff from '@lucide/svelte/icons/eye-off';
import File from '@lucide/svelte/icons/file';
import FileCode from '@lucide/svelte/icons/file-code';
import FileDiff from '@lucide/svelte/icons/file-diff';
import FileSearch from '@lucide/svelte/icons/file-search';
import FileText from '@lucide/svelte/icons/file-text';
import FlaskConical from '@lucide/svelte/icons/flask-conical';
import Folder from '@lucide/svelte/icons/folder';
import FolderGit from '@lucide/svelte/icons/folder-git';
import FolderGit2 from '@lucide/svelte/icons/folder-git-2';
import FolderPlus from '@lucide/svelte/icons/folder-plus';
import FolderTree from '@lucide/svelte/icons/folder-tree';
import GitBranch from '@lucide/svelte/icons/git-branch';
import GitFork from '@lucide/svelte/icons/git-fork';
import GitMerge from '@lucide/svelte/icons/git-merge';
import GitPullRequest from '@lucide/svelte/icons/git-pull-request';
import GitPullRequestArrow from '@lucide/svelte/icons/git-pull-request-arrow';
import GitPullRequestClosed from '@lucide/svelte/icons/git-pull-request-closed';
import GitPullRequestDraft from '@lucide/svelte/icons/git-pull-request-draft';
import Globe from '@lucide/svelte/icons/globe';
import History from '@lucide/svelte/icons/history';
import Hammer from '@lucide/svelte/icons/hammer';
import Image from '@lucide/svelte/icons/image';
import Keyboard from '@lucide/svelte/icons/keyboard';
import Laptop from '@lucide/svelte/icons/laptop';
import Link from '@lucide/svelte/icons/link';
import Link2 from '@lucide/svelte/icons/link-2';
import ListChecks from '@lucide/svelte/icons/list-checks';
import ListFilter from '@lucide/svelte/icons/list-filter';
import ListPlus from '@lucide/svelte/icons/list-plus';
import ListTodo from '@lucide/svelte/icons/list-todo';
import LoaderCircle from '@lucide/svelte/icons/loader-circle';
import Maximize from '@lucide/svelte/icons/maximize';
import Maximize2 from '@lucide/svelte/icons/maximize-2';
import MessageCircle from '@lucide/svelte/icons/message-circle';
import MessageCircleQuestion from '@lucide/svelte/icons/message-circle-question';
import MessageSquare from '@lucide/svelte/icons/message-square';
import MessageSquareDashed from '@lucide/svelte/icons/message-square-dashed';
import MessagesSquare from '@lucide/svelte/icons/messages-square';
import Mic from '@lucide/svelte/icons/mic';
import MicOff from '@lucide/svelte/icons/mic-off';
import Minimize2 from '@lucide/svelte/icons/minimize-2';
import Minus from '@lucide/svelte/icons/minus';
import Lock from '@lucide/svelte/icons/lock';
import LockOpen from '@lucide/svelte/icons/lock-open';
import Monitor from '@lucide/svelte/icons/monitor';
import PanelBottom from '@lucide/svelte/icons/panel-bottom';
import PanelLeft from '@lucide/svelte/icons/panel-left';
import PanelLeftClose from '@lucide/svelte/icons/panel-left-close';
import PanelRight from '@lucide/svelte/icons/panel-right';
import Paperclip from '@lucide/svelte/icons/paperclip';
import Pencil from '@lucide/svelte/icons/pencil';
import Pin from '@lucide/svelte/icons/pin';
import PinOff from '@lucide/svelte/icons/pin-off';
import Play from '@lucide/svelte/icons/play';
import Plus from '@lucide/svelte/icons/plus';
import Redo2 from '@lucide/svelte/icons/redo-2';
import RefreshCw from '@lucide/svelte/icons/refresh-cw';
import RadioTower from '@lucide/svelte/icons/radio-tower';
import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
import Scale from '@lucide/svelte/icons/scale';
import Scan from '@lucide/svelte/icons/scan';
import Search from '@lucide/svelte/icons/search';
import Server from '@lucide/svelte/icons/server';
import Settings from '@lucide/svelte/icons/settings';
import Settings2 from '@lucide/svelte/icons/settings-2';
import Shield from '@lucide/svelte/icons/shield';
import ShieldCheck from '@lucide/svelte/icons/shield-check';
import ShieldOff from '@lucide/svelte/icons/shield-off';
import ShieldQuestion from '@lucide/svelte/icons/shield-question';
import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
import Sparkles from '@lucide/svelte/icons/sparkles';
import Square from '@lucide/svelte/icons/square';
import SquareArrowOutUpRight from '@lucide/svelte/icons/square-arrow-out-up-right';
import Star from '@lucide/svelte/icons/star';
import SquareMenu from '@lucide/svelte/icons/square-menu';
import SquarePen from '@lucide/svelte/icons/square-pen';
import SquareSplitHorizontal from '@lucide/svelte/icons/square-split-horizontal';
import SquareSplitVertical from '@lucide/svelte/icons/square-split-vertical';
import SquareTerminal from '@lucide/svelte/icons/square-terminal';
import Table2 from '@lucide/svelte/icons/table-2';
import Terminal from '@lucide/svelte/icons/terminal';
import TextSearch from '@lucide/svelte/icons/text-search';
import Trash2 from '@lucide/svelte/icons/trash-2';
import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
import Undo2 from '@lucide/svelte/icons/undo-2';
import Unplug from '@lucide/svelte/icons/unplug';
import UserRound from '@lucide/svelte/icons/user-round';
import Video from '@lucide/svelte/icons/video';
import WrapText from '@lucide/svelte/icons/wrap-text';
import Wrench from '@lucide/svelte/icons/wrench';
import X from '@lucide/svelte/icons/x';
import Archive from '@lucide/svelte/icons/archive';
import Trash from '@lucide/svelte/icons/trash';
import ArrowLeft from '@lucide/svelte/icons/arrow-left';
import ArrowRight from '@lucide/svelte/icons/arrow-right';
import Zap from '@lucide/svelte/icons/zap';
import Rows3 from '@lucide/svelte/icons/rows-3';
import Columns2 from '@lucide/svelte/icons/columns-2';
import Pilcrow from '@lucide/svelte/icons/pilcrow';
import FlaskConicalOff from '@lucide/svelte/icons/flask-conical-off';
import Info from '@lucide/svelte/icons/info';
import RotateCw from '@lucide/svelte/icons/rotate-cw';

/**
 * Every Lucide icon the Code section draws, by T3 Code's name for it (D4, operator 2026-11-21: "Lucide now"; ISC
 * licence in `LICENSE-Lucide.txt`). This is the one list of icons to redraw in Anima's own set later: add an icon here,
 * never import Lucide elsewhere (the lint refuses it).
 */
import ClaudeMark from './ClaudeMark.svelte';
import OpenAiMark from './OpenAiMark.svelte';

export const CODE_ICONS = {
  claude: ClaudeMark,
  openai: OpenAiMark,
  grok: GrokMark,
  copilot: CopilotMark,
  opencode: OpencodeMark,
  'rows-3': Rows3,
  'columns-2': Columns2,
  'pilcrow': Pilcrow,
  'flask-conical-off': FlaskConicalOff,
  'info': Info,
  'rotate-cw': RotateCw,
  'arrow-right': ArrowRight,
  'arrow-left': ArrowLeft,
  'trash': Trash,
  'archive': Archive,
  'alarm-clock': AlarmClock,
  'alarm-clock-off': AlarmClockOff,
  'arrow-down': ArrowDown,
  'arrow-right-left': ArrowRightLeft,
  'arrow-up': ArrowUp,
  'arrow-up-right': ArrowUpRight,
  bot: Bot,
  brain: Brain,
  bug: Bug,
  cable: Cable,
  'calendar-clock': CalendarClock,
  'chart-no-axes-column': ChartNoAxesColumn,
  check: Check,
  'chevron-down': ChevronDown,
  'chevron-left': ChevronLeft,
  'chevron-right': ChevronRight,
  'chevron-up': ChevronUp,
  'chevrons-down-up': ChevronsDownUp,
  'chevrons-up-down': ChevronsUpDown,
  'circle-alert': CircleAlert,
  'circle-check': CircleCheck,
  'circle-dashed': CircleDashed,
  'circle-dot': CircleDot,
  'circle-dot-dashed': CircleDotDashed,
  clock: Clock,
  cloud: Cloud,
  'code-xml': CodeXml,
  copy: Copy,
  'corner-left-up': CornerLeftUp,
  'corner-up-right': CornerUpRight,
  download: Download,
  ellipsis: Ellipsis,
  'external-link': ExternalLink,
  eye: Eye,
  'eye-off': EyeOff,
  file: File,
  'file-code': FileCode,
  'file-diff': FileDiff,
  'file-search': FileSearch,
  'file-text': FileText,
  'flask-conical': FlaskConical,
  folder: Folder,
  'folder-git': FolderGit,
  'folder-git-2': FolderGit2,
  'folder-plus': FolderPlus,
  'folder-tree': FolderTree,
  'git-branch': GitBranch,
  'git-fork': GitFork,
  'git-merge': GitMerge,
  'git-pull-request': GitPullRequest,
  'git-pull-request-arrow': GitPullRequestArrow,
  'git-pull-request-closed': GitPullRequestClosed,
  'git-pull-request-draft': GitPullRequestDraft,
  globe: Globe,
  history: History,
  hammer: Hammer,
  image: Image,
  keyboard: Keyboard,
  laptop: Laptop,
  link: Link,
  'link-2': Link2,
  'list-checks': ListChecks,
  'list-filter': ListFilter,
  'list-plus': ListPlus,
  'list-todo': ListTodo,
  'loader-circle': LoaderCircle,
  maximize: Maximize,
  'maximize-2': Maximize2,
  'message-circle': MessageCircle,
  'message-circle-question': MessageCircleQuestion,
  'message-square': MessageSquare,
  'message-square-dashed': MessageSquareDashed,
  'messages-square': MessagesSquare,
  mic: Mic,
  'mic-off': MicOff,
  'minimize-2': Minimize2,
  minus: Minus,
  lock: Lock,
  'lock-open': LockOpen,
  monitor: Monitor,
  'panel-bottom': PanelBottom,
  'panel-left': PanelLeft,
  'panel-left-close': PanelLeftClose,
  'panel-right': PanelRight,
  paperclip: Paperclip,
  pencil: Pencil,
  pin: Pin,
  'pin-off': PinOff,
  play: Play,
  plus: Plus,
  'redo-2': Redo2,
  'refresh-cw': RefreshCw,
  'radio-tower': RadioTower,
  'rotate-ccw': RotateCcw,
  scale: Scale,
  scan: Scan,
  search: Search,
  server: Server,
  settings: Settings,
  'settings-2': Settings2,
  shield: Shield,
  'shield-check': ShieldCheck,
  'shield-off': ShieldOff,
  'shield-question': ShieldQuestion,
  'sliders-horizontal': SlidersHorizontal,
  sparkles: Sparkles,
  square: Square,
  'square-arrow-out-up-right': SquareArrowOutUpRight,
  star: Star,
  'square-menu': SquareMenu,
  'square-pen': SquarePen,
  'square-split-horizontal': SquareSplitHorizontal,
  'square-split-vertical': SquareSplitVertical,
  'square-terminal': SquareTerminal,
  'table-2': Table2,
  terminal: Terminal,
  'text-search': TextSearch,
  'trash-2': Trash2,
  'triangle-alert': TriangleAlert,
  'undo-2': Undo2,
  unplug: Unplug,
  'user-round': UserRound,
  video: Video,
  'wrap-text': WrapText,
  wrench: Wrench,
  x: X,
  zap: Zap,
} as const;

export type CodeIconName = keyof typeof CODE_ICONS;
