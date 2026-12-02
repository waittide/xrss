export type UserRole = 'admin' | 'user'
export type EntryStatus = 'unread' | 'read' | 'removed'

export interface UserPreferences {
  language: string
  theme_mode: 'system' | 'light' | 'dark'
  theme_seed: string
  amoled_dark: boolean
  timezone: string
  entry_sorting_direction: 'asc' | 'desc'
  entry_sorting_order: 'published_at' | 'created_at' | 'id' | 'status'
  entries_per_page: number
  mark_read_on_view: boolean
  show_reading_time: boolean
  default_reading_speed: number
  cjk_reading_speed: number
  ui_font?: string
  app_icon?: string
  show_title_suffix?: boolean
  category_order?: string[]
}

export interface CustomFontDto {
  id: string
  name: string
  file_name: string
  format: 'ttf' | 'otf' | 'woff' | 'woff2'
  size_bytes: number
  created_at?: string
  url?: string
}

export interface UserDto {
  id: number
  username: string
  display_name: string
  role: UserRole
  is_admin: boolean
  is_active: boolean
  preferences: UserPreferences
  last_login_at: string | null
  created_at: string
  updated_at: string
}

export interface ApiKeyDto {
  id: number
  user_id: number
  token: string
  description: string
  last_used_at: string | null
  created_at: string
}

export interface CategoryDto {
  id: number
  user_id: number
  title: string
  hide_globally: boolean
  feed_count: number
  unread_count: number
  read_count?: number
  starred_count?: number
  created_at: string
  updated_at: string
}

export interface FeedDto {
  id: number
  user_id: number
  category_id: number
  category_title: string
  feed_url: string
  site_url: string
  title: string
  description: string
  icon_id: number | null
  checked_at: string | null
  next_check_at: string | null
  parsing_error_message: string
  parsing_error_count: number
  scraper_rules: string
  rewrite_rules: string
  blocklist_rules: string
  keeplist_rules: string
  crawler: boolean
  user_agent: string
  disabled: boolean
  ignore_http_cache: boolean
  hide_globally: boolean
  unread_count: number
  read_count: number
  starred_count?: number
  created_at: string
  updated_at: string
}

export interface EnclosureDto {
  id: number
  user_id: number
  entry_id: number
  url: string
  mime_type: string
  size: number
  media_progression: number
}

export interface FeedSummaryDto {
  id: number
  user_id: number
  category_id: number
  category_title: string
  title: string
  site_url: string
  feed_url: string
  icon_id: number | null
  hide_globally: boolean
}

export interface EntryDto {
  id: number
  user_id: number
  feed_id: number
  status: EntryStatus
  hash: string
  title: string
  url: string
  comments_url: string
  published_at: string
  created_at: string
  changed_at: string
  content: string
  author: string
  share_code: string
  starred: boolean
  reading_time: number
  tags: string[]
  enclosures: EnclosureDto[]
  feed: FeedSummaryDto
}

export interface EntryPageDto {
  total: number
  entries: EntryDto[]
}

export interface DiscoveredFeedDto {
  url: string
  title: string
  feed_type: string
}

export interface RefreshSummaryDto {
  total_feeds: number
  refreshed: number
  new_entries: number
  failed: number
}

export interface SystemOverviewDto {
  version: string
  polling_interval_secs: number
  categories_count: number
  feeds_count: number
  errored_feeds_count: number
  unread_entries_count: number
  read_entries_count: number
  users_count: number | null
  protocols: {
    miniflux_v1: { enabled: boolean; endpoint: string; auth: string }
    fever: { enabled: boolean; endpoint: string; api_key?: string; auth?: string }
    google_reader: { enabled: boolean; endpoint: string; login_endpoint?: string; auth?: string }
  }
}

export interface PluginRouteMetaDto {
  path: string
  name: string
  description: string
  example: string
  parameters: Record<string, string>
}

export interface PluginSettingOptionDto {
  label: string
  value: string
}

export interface PluginSettingFieldDto {
  key: string
  label: string
  type: 'text' | 'password' | 'select' | 'switch' | string
  description: string
  default: unknown
  options: PluginSettingOptionDto[]
}

export interface UserPluginDto {
  id: number
  user_id: number
  plugin_id: string
  name: string
  version: string
  description: string
  base_url: string
  group: string
  enabled: boolean
  code: string
  source_url: string
  sha256: string
  routes: PluginRouteMetaDto[]
  settings_schema: PluginSettingFieldDto[]
  settings_values: Record<string, unknown>
  created_at: string
  updated_at: string
}

export interface PluginListResponseDto {
  default_market_url: string
  plugins: UserPluginDto[]
}

export interface MarketPluginEntryDto {
  id: string
  name: string
  version: string
  description: string
  base_url: string
  group: string
  path: string
  download_url: string
  sha256: string
  routes: Array<{ path?: string; name?: string; example?: string }>
  market_name: string
  market_url: string
}

export interface MarketSummaryDto {
  url: string
  name: string
  plugin_count: number
}

export interface MarketFetchErrorDto {
  market_url: string
  error: string
}

export interface MarketCatalogDto {
  repos: string[]
  markets: MarketSummaryDto[]
  plugins: MarketPluginEntryDto[]
  errors: MarketFetchErrorDto[]
}

export interface PluginMarketsResponseDto {
  default_repo: string
  repos: string[]
}

export interface PluginFeedItemDto {
  title: string
  link: string
  description: string
  content: string
  pub_date: string
  author: string
  guid: string
  category: string[]
}

export interface PluginFeedDataDto {
  title: string
  description: string
  link: string
  image: string
  items: PluginFeedItemDto[]
}
