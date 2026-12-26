<!-- Written by parity/pages.mjs from docs/purposes.json -->
# All 161 components

By what they are for. A link goes to the component's picture, example and options. The module is in
`beui::`, and the feature is what `Cargo.toml` calls it.

## Buttons

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Button](motion.md#button) | The standard button, with variants for links, loading states, a pull towards the pointer and a metal look. | `button` | `button` |
| [Animated CTA Buttons](motion.md#animated-cta-buttons) | Buttons for the main action of a page: one with an arrow, one to hold and one to slide. | `expanding_arrow_button` | `expanding-arrow-button` |
| [Action Swap](motion.md#action-swap) | A button, a text or an icon that changes its content with a blur, for states such as Copy and Copied. | `action_swap` | `action-swap` |
| [Expandable Control](motion.md#expandable-control) | A round icon button that opens to show its label, and a chip that opens to show an action. | `expandable_control` | `expandable-control` |
| [Copy Button](micro-interactions.md#copy-button) | Copies text and shows that it did. | `copy_button` | `copy-button` |
| [Delete Button](micro-interactions.md#delete-button) | A bin that asks again before it deletes, and shows how that goes. | `delete_button` | `delete-button` |
| [Download Button](micro-interactions.md#download-button) | A button that is its own progress bar. | `download_button` | `download-button` |
| [Send Button](micro-interactions.md#send-button) | A paper plane that takes off, and shows sending and sent. | `send_button` | `send-button` |
| [Refresh Button](micro-interactions.md#refresh-button) | Arrows that turn while something is loaded again. | `refresh_button` | `refresh-button` |
| [Resend Button](micro-interactions.md#resend-button) | Sends a code again, once its countdown is over. | `resend_button` | `resend-button` |
| [Share Button](micro-interactions.md#share-button) | Opens a fan of actions on an arc. | `share_button` | `share-button` |
| [Add to Cart](micro-interactions.md#add-to-cart) | Turns into a quantity stepper once pressed. | `add_to_cart` | `add-to-cart` |
| [Back To Top](micro-interactions.md#back-to-top) | Appears after scrolling, shows how far, and scrolls back. | `back_to_top` | `back-to-top` |
| [Theme Toggle](motion.md#theme-toggle) | Switches the app between light and dark, with a reveal over the window. | `theme_toggle` | `theme-toggle` |

## Toggles and reactions

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Like Button](micro-interactions.md#like-button) | A heart with a count. | `like_button` | `like-button` |
| [Bookmark Button](micro-interactions.md#bookmark-button) | Saves and unsaves. | `bookmark_button` | `bookmark-button` |
| [Upvote Button](micro-interactions.md#upvote-button) | An arrow with a count of votes. | `upvote_button` | `upvote-button` |
| [Follow Button](micro-interactions.md#follow-button) | Follow and Following, with a spinner while the app works. | `follow_button` | `follow-button` |
| [Pin Button](micro-interactions.md#pin-button) | Pins and unpins. | `pin_button` | `pin-button` |
| [Mute Toggle](micro-interactions.md#mute-toggle) | Sound on and off. | `mute_toggle` | `mute-toggle` |
| [Lock Toggle](micro-interactions.md#lock-toggle) | Locked and unlocked. | `lock_toggle` | `lock-toggle` |
| [Clap Button](micro-interactions.md#clap-button) | Counts claps, one for each press or many while it is held. | `clap_button` | `clap-button` |
| [Reaction Picker](micro-interactions.md#reaction-picker) | A tray of emoji reactions with a count. | `reaction_picker` | `reaction-picker` |
| [Star Rating](micro-interactions.md#star-rating) | A rating in stars. | `star_rating` | `star-rating` |
| [Poll Vote](micro-interactions.md#poll-vote) | A poll with one tap to vote, which then shows the shares. | `poll_vote` | `poll-vote` |

## Forms

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Input](motion.md#input) | A text field with label, icons, error, success and password mode. | `input` | `input` |
| [Password Reveal](micro-interactions.md#password-reveal) | A password field with an eye that shows and hides the text. | `password_reveal` | `password-reveal` |
| [OTP Input](blocks.md#otp-input) | A code of single digits, with error and success. | `otp_input` | `otp-input` |
| [Checkbox](motion.md#checkbox) | A box that is on, off or partly on. | `checkbox` | `checkbox` |
| [Radio Group](motion.md#radio-group) | One choice of a few, all in view. | `radio` | `radio` |
| [Switch](motion.md#switch) | On or off, with effect at once. | `switch` | `switch` |
| [Select](motion.md#select) | One choice from a list that opens. | `select` | `select` |
| [Combobox](motion.md#combobox) | One choice from a list with a search field. | `combobox` | `combobox` |
| [Multi Select](motion.md#multi-select) | Many choices from a list with a search field, shown as tokens. | `multi_select` | `multi-select` |
| [Adaptive Stepper](motion.md#adaptive-stepper) | A number with minus and plus. | `adaptive_stepper` | `adaptive-stepper` |
| [Range Slider](motion.md#range-slider) | A number on a track, in six designs. | `range_slider` | `range-slider` |
| [Date Range Picker](motion.md#date-range-picker) | A date or a range of dates from a calendar. | `date_range_picker` | `date-range-picker` |
| [Wheel Picker](motion.md#wheel-picker) | A wheel of choices, as for a time on a phone. | `wheel_picker` | `wheel-picker` |
| [Arc Picker](motion.md#arc-picker) | A choice of texts on an arc that turns. | `arc_picker` | `arc-picker` |
| [Color Picker](motion.md#color-picker) | Any color, with area, sliders, hex field and presets. | `color_picker` | `color-picker` |
| [Animated Color Selector](motion.md#animated-color-selector) | One of a few given colors. | `color_selector` | `color-selector` |
| [File Upload](blocks.md#file-upload) | Two parts: files to attach, with links and audio, and a queue with progress. | `file_upload` | `file-upload` |
| [Task Check](micro-interactions.md#task-check) | A task that can be ticked off, with a line drawn through it. | `task_check` | `task-check` |
| [Sign Up Form](blocks.md#sign-up-form) | A whole form for a new account, with checks and password strength. | `signup_form` | `signup-form` |
| [Feedback Widget](blocks.md#feedback-widget) | A button in a corner that opens a form for feedback. | `feedback_widget` | `feedback-widget` |

## Navigation

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Tabs](motion.md#tabs) | Tabs with an optional panel below them, as pills, segments or underlined. | `tabs` | `tabs` |
| [Expandable Tabs](blocks.md#expandable-tabs) | A bar of icons in which the selected one shows its label, with a panel above. | `expandable_tabs` | `expandable-tabs` |
| [Morphing Tabs](blocks.md#morphing-tabs) | Tabs that can be reordered, the selected one joined to its panel. | `morphing_tabs` | `morphing-tabs` |
| [Animated Sidebar](motion.md#animated-sidebar) | The sidebar and page of an app, which folds to icons and becomes a sheet in a narrow window. | `animated_sidebar` | `animated-sidebar` |
| [Bounce Sidebar](motion.md#bounce-sidebar) | A plain list of destinations with a dot that jumps between them. | `bounce_sidebar` | `bounce-sidebar` |
| [AI Sidebar](agents.md#ai-sidebar) | A tree of folders, projects, files and bookmarks for a chat app, with renaming and moving. | `ai_sidebar` | `ai-sidebar` |
| [Animated Breadcrumb](motion.md#animated-breadcrumb) | The path to the current page, with a menu for what doesn't fit. | `breadcrumb` | `breadcrumb` |
| [Animated Pagination](motion.md#animated-pagination) | Page numbers with previous and next. | `pagination` | `pagination` |
| [Dock](motion.md#dock) | A row of icons in groups, as at the bottom of a screen. | `dock` | `dock` |
| [File Tree](motion.md#file-tree) | Folders and files that open and close. | `file_tree` | `file-tree` |
| [Preview Rail](motion.md#preview-rail) | Ticks at the edge that show a preview of where they lead. | `preview_rail` | `preview-rail` |
| [Command Palette](blocks.md#command-palette) | A window of commands with search, for Cmd+K. | `command_palette` | `command-palette` |
| [Morphing Search](blocks.md#morphing-search) | A search field, or chips, that grows into its results. | `morphing_search` | `morphing-search` |

## Menus and dialogs

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Dropdown Menu](motion.md#dropdown-menu) | A menu on a button, with submenus, checks and choices. | `dropdown_menu` | `dropdown-menu` |
| [Animated Context Menu](motion.md#animated-context-menu) | A menu on a right click. | `context_menu` | `context-menu` |
| [Tooltip](motion.md#tooltip) | A few words about what the pointer or the focus is on. | `tooltip` | `tooltip` |
| [Popover](motion.md#popover) | A panel with any content next to what opens it. | `popover` | `popover` |
| [Center Morph Modal](motion.md#center-morph-modal) | A dialog in the middle of the window. | `center_morph_modal` | `center-morph-modal` |
| [Morphing Modal](motion.md#morphing-modal) | A dialog with several views whose height follows them. | `morphing_modal` | `morphing-modal` |
| [Drawer](motion.md#drawer) | A panel from the left or right edge. | `drawer` | `drawer` |
| [Bottom Sheet](motion.md#bottom-sheet) | A sheet from the bottom edge that is dragged to its heights. | `bottom_sheet` | `bottom-sheet` |
| [Bloom Menu](blocks.md#bloom-menu) | A button that grows into a grid of actions. | `bloom_menu` | `bloom-menu` |
| [Liquid Action Menu](blocks.md#liquid-action-menu) | A round button whose actions flow out of it. | `liquid_action_menu` | `liquid-action-menu` |
| [Expandable Action Bar](blocks.md#expandable-action-bar) | A row of icons that show their labels on hover. | `expandable_action_bar` | `expandable-action-bar` |
| [Overflow Actions](blocks.md#overflow-actions) | A row of actions with a button for the rest. | `overflow_actions` | `overflow-actions` |
| [Dynamic Island](blocks.md#dynamic-island) | A pill that changes size with what it shows, as on a phone. | `dynamic_island` | `dynamic-island` |

## Feedback and status

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Animated Toast Stack](motion.md#animated-toast-stack) | Toasts that any code can show. | `animated_toast_stack` | `animated-toast-stack` |
| [Animated Alert](motion.md#animated-alert) | A message in the page, with an icon, an action and a close button. | `alert` | `alert` |
| [Animated Badge](motion.md#animated-badge) | A small label for a state, with an icon or a pulse. | `animated_badge` | `animated-badge` |
| [Status Icon](micro-interactions.md#status-icon) | One icon for syncing, done, warning and failed. | `status_icon` | `status-icon` |
| [Loader](motion.md#loader) | A loading indicator in seventeen designs. | `loader` | `loader` |
| [Agent Loading States](agents.md#agent-loading-states) | What an agent shows while it works: shimmering text, steps, or phrases in turn. | `loading_states` | `loading-states` |
| [Notification Bell](micro-interactions.md#notification-bell) | A bell with a count. | `notification_bell` | `notification-bell` |
| [Notification Stack](blocks.md#notification-stack) | Notifications in a stack that opens to a list. | `notification_stack` | `notification-stack` |
| [Message Status](micro-interactions.md#message-status) | Sending, sent, delivered and read, for a chat. | `message_status` | `message-status` |
| [Confetti](micro-interactions.md#confetti) | Confetti from a button or a point. | `confetti` | `confetti` |
| [Click Burst](micro-interactions.md#click-burst) | Sparks where its content is pressed. | `click_burst` | `click-burst` |
| [404 / Not Found](blocks.md#404--not-found) | Whole pages for something that isn't there, in five designs. | `not_found` | `not-found` |

## Lists and data

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Table](motion.md#table) | Rows and columns with sorting, selection and editing, for tens of thousands of rows. | `table` | `table` |
| [Sortable List](motion.md#sortable-list) | A list that is reordered by dragging or by keyboard. | `sortable_stack` | `sortable-stack` |
| [Swipeable List](blocks.md#swipeable-list) | Rows that are swiped to show actions. | `swipeable_list` | `swipeable-list` |
| [Infinite Masonry](blocks.md#infinite-masonry) | Cards of different heights in columns, which loads more at the end. | `infinite_masonry` | `infinite-masonry` |
| [Timeline](motion.md#timeline) | Events by date, one in focus, moved by dragging. | `timeline` | `timeline` |
| [Bouncy Accordion](motion.md#bouncy-accordion) | Rows of which one is open. | `bouncy_accordion` | `bouncy-accordion` |
| [Animated Collapsible](motion.md#animated-collapsible) | One part that opens and closes. | `collapsible` | `collapsible` |
| [Pull to Refresh](motion.md#pull-to-refresh) | A list that loads again when it is pulled down. | `pull_to_refresh` | `pull-to-refresh` |
| [Availability Scheduler](blocks.md#availability-scheduler) | The hours of each day of a week. | `availability_scheduler` | `availability-scheduler` |
| [Fixtures](blocks.md#fixtures) | The rounds of a tournament, as a tree or a wheel. | `knockout_bracket` | `knockout-bracket` |
| [Flight Seat Map](blocks.md#flight-seat-map) | The seats of a plane, to pick from. | `flight_seat_map` | `flight-seat-map` |

## Cards and media

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Card](motion.md#card) | A surface with header, content and footer, which can be selected. | `card` | `card` |
| [Tilt Card](motion.md#tilt-card) | Tilts its content towards the pointer. | `tilt_card` | `tilt-card` |
| [Animated Avatar Group](motion.md#animated-avatar-group) | An avatar, or several that overlap and spread on hover. | `avatar_group` | `avatar-group` |
| [Aspect Ratio](motion.md#aspect-ratio) | Keeps its content in a ratio of width to height. | `aspect_ratio` | `aspect-ratio` |
| [Image Viewer](motion.md#image-viewer) | Pictures that open large, with zoom and swiping. | `image_viewer` | `image-viewer` |
| [Before After Slider](motion.md#before-after-slider) | Two pictures with a divider to drag. | `before_after_slider` | `before-after-slider` |
| [Cylinder Carousel](motion.md#cylinder-carousel) | A carousel on the inside of a cylinder. | `cylinder_carousel` | `cylinder-carousel` |
| [Bookshelf](motion.md#bookshelf) | Books whose spines open to their covers. | `bookshelf` | `bookshelf` |
| [Project Folder](blocks.md#project-folder) | A folder that shows its files on hover and opens over the page. | `project_folder` | `project-folder` |
| [Card Folder](blocks.md#card-folder) | A card in a purse that lifts out. | `card_folder` | `card-folder` |
| [Swipe Deck](blocks.md#swipe-deck) | A stack of cards to swipe left or right. | `swipe_deck` | `swipe-deck` |
| [Card Dealer](blocks.md#card-dealer) | A deck, a hand and a discard pile of playing cards. | `card_dealer` | `card-dealer` |
| [Marquee](motion.md#marquee) | Content that runs past without end. | `marquee` | `marquee` |
| [QR Code](motion.md#qr-code) | A QR code that builds itself. | `qr_code` | `qr-code` |

## Text and numbers

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Text Animation](motion.md#text-animation) | Text that appears, shimmers, scrambles or cascades. | `text_animation` | `text-animation` |
| [Text Morph](micro-interactions.md#text-morph) | Text whose letters move when it changes. | `text_morph` | `text-morph` |
| [Number Animation](motion.md#number-animation) | Numbers that count up, roll or change digit by digit. | `number` | `number` |
| [Split-Flap](motion.md#split-flap) | Letters that flip as on an old departure board. | `split_flap` | `split-flap` |
| [Particle Morph](motion.md#particle-morph) | A word or an icon made of dots that fly into the next one. | `particle_morph` | `particle-morph` |

## Effects

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Shared Layout Background](motion.md#shared-layout-background) | A highlight that glides between the items under the pointer. | `shared_layout_bg` | `shared-layout-bg` |
| [Scroll Animation](motion.md#scroll-animation) | Smooth scrolling, a bar for progress, parallax, and content that appears as it comes into view. | `scroll_animation` | `scroll-animation` |
| [Shader Background](motion.md#shader-background) | Moving backgrounds, such as gradients, waves and dots. | `shader_background` | `shader-background` |
| [Wave Reveal](motion.md#wave-reveal) | Changes from one screen to another behind a wave. | `wave_reveal` | `wave-reveal` |
| [Sounds](sounds.md#sounds) | Fifty short sounds for an interface. Components play theirs with `.sound(true)`. | `sounds` | `sounds` |

## Chat and agents

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Chat App](agents.md#chat-app) | A whole chat with an agent, put together from the parts below. | `chat_app` | `chat-app` |
| [Message Scroller](agents.md#message-scroller) | The conversation, which stays at the end while an answer streams in. | `message_scroller` | `message-scroller` |
| [Message](agents.md#message) | A row of a conversation: avatar, bubble, header and footer, on the side of who wrote it. | `message` | `message` |
| [Message Bubble](agents.md#message-bubble) | The bubble alone, for a chat with a layout of its own. `message` has it too. | `message_bubble` | `message-bubble` |
| [Streaming Response](agents.md#streaming-response) | An answer that is being written, then with copy, retry, rating and sources. | `streaming_response` | `streaming-response` |
| [Prompt Input](agents.md#prompt-input) | The field for the prompt, with files, models, commands, send and stop. | `prompt_input` | `prompt-input` |
| [Agent Activity](agents.md#agent-activity) | What an agent did: thoughts, searches, tools and steps. | `agent_activity` | `agent-activity` |
| [Todo List](agents.md#todo-list) | The tasks of an agent and how far they are. | `todo_list` | `todo-list` |
| [Tool Approval](agents.md#tool-approval) | Asks whether an agent may use a tool. | `tool_approval` | `tool-approval` |
| [Tool Result](agents.md#tool-result) | What a command or a request gave back. | `tool_result` | `tool-result` |
| [Approval Card](agents.md#approval-card) | Asks the user to approve a plan or to answer questions. | `approval_card` | `approval-card` |
| [Code Block](agents.md#code-block) | Code with syntax colors, which may still be growing. | `code_block` | `code-block` |
| [File Diff](agents.md#file-diff) | The changes to a file, line by line. | `file_diff` | `file-diff` |
| [Citations](agents.md#citations) | Numbers in the text and the list of sources they stand for. | `citations` | `citations` |
| [Image Generation](agents.md#image-generation) | A picture that is being made, from the wait to the result. | `image_generation` | `image-generation` |
| [Context Meter](agents.md#context-meter) | How much of a model's context is used, and by what. | `context_meter` | `context-meter` |
| [Voice Note](agents.md#voice-note) | Records a voice message. | `voice_note` | `voice-note` |
| [Voice Orb](agents.md#voice-orb) | A ball that moves with a voice. | `voice_orb` | `voice-orb` |

## Charts

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Line Chart](charts.md#line-chart) | Lines or areas over categories. | `line_chart` | `line-chart` |
| [Bar Chart](charts.md#bar-chart) | Bars side by side or stacked, upright or lying. | `bar_chart` | `bar-chart` |
| [Sparkline](charts.md#sparkline) | A small line without axes, for a card or a table. | `sparkline` | `sparkline` |
| [Donut Chart](charts.md#donut-chart) | Shares as a ring. | `donut_chart` | `donut-chart` |
| [Composition Chart](charts.md#composition-chart) | Shares of a whole over time, as bars or areas. | `composition_chart` | `composition-chart` |
| [Treemap](charts.md#treemap) | Shares as tiles. | `treemap` | `treemap` |
| [Funnel Chart](charts.md#funnel-chart) | How many are left after each step. | `funnel_chart` | `funnel-chart` |
| [Sankey Chart](charts.md#sankey-chart) | Flows between stages. | `sankey_chart` | `sankey-chart` |
| [Bump Chart](charts.md#bump-chart) | Ranks over time. | `bump_chart` | `bump-chart` |
| [Dot Histogram](charts.md#dot-histogram) | One dot for each event, by value and then by year. | `dot_histogram` | `dot-histogram` |
| [Heat Calendar](charts.md#heat-calendar) | A year of days, colored by activity. | `heat_calendar` | `heat-calendar` |
| [Status Bar](charts.md#status-bar) | Up and down over time, as for a service. | `status_bar` | `status-bar` |
| [Candlestick Chart](charts.md#candlestick-chart) | Prices as candles, with volume. | `candlestick_chart` | `candlestick-chart` |
| [Volume Profile](charts.md#volume-profile) | Volume at each price. | `volume_profile` | `volume-profile` |
| [Order Book](charts.md#order-book) | Bids and asks with their depth. | `order_book` | `order-book` |
| [Liquidity Heatmap](charts.md#liquidity-heatmap) | Liquidity by price and time. | `liquidity_heatmap` | `liquidity-heatmap` |
| [Price Target Fan](charts.md#price-target-fan) | A price and where analysts expect it. | `price_target_fan` | `price-target-fan` |
| [Returns Calendar](charts.md#returns-calendar) | Returns by month and year. | `returns_calendar` | `returns-calendar` |

## Money and games

| Component | What it is | Module | Feature |
| --- | --- | --- | --- |
| [Multi-chain Swap](blocks.md#multi-chain-swap) | Exchanges one token for another, across chains. | `swap` | `swap` |
| [Wallet Card](blocks.md#wallet-card) | The balance of a wallet, with accounts and actions. | `wallet_card` | `wallet-card` |
| [Prediction Market](blocks.md#prediction-market) | A market to list, and a ticket to trade on it. | `prediction_market` | `prediction-market` |
| [Crash](casino.md#crash) | A multiplier that climbs until it crashes, in three designs. | `crash` | `crash` |
| [Mines](casino.md#mines) | A board of tiles with gems and mines. | `mines` | `mines` |
| [Plinko](casino.md#plinko) | Balls that fall through pegs. | `plinko` | `plinko` |
| [Slide](casino.md#slide) | A reel of multipliers that stops at one. | `slide_game` | `slide-game` |
