# browser-use-rs MCP Server Documentation

A lightweight Rust library for browser automation via Chrome DevTools Protocol (CDP), featuring a built-in Model Context Protocol (MCP) server for AI-driven browser automation.

## Overview

**browser-use-rs** is a pure Rust implementation of browser automation that directly controls Chrome/Chromium browsers via the Chrome DevTools Protocol (CDP). It provides:

- **Zero Node.js dependency** - Pure Rust implementation
- **Lightweight & Fast** - No heavy runtime, minimal overhead
- **MCP Integration** - Built-in Model Context Protocol server for AI-driven automation
- **Simple API** - Easy-to-use tools for common browser operations

## Installation

```bash
cargo add browser-use
```

### Features

- Navigate, click, input, screenshot, extract content
- DOM extraction with indexed interactive elements
- CSS selector or numeric index-based element targeting
- Thread-safe browser session management

## Requirements

- Rust 1.70+
- Chrome or Chromium installed

## MCP Server Usage

The recommended way to use this library is via the Model Context Protocol (MCP) server, which exposes browser automation tools to AI agents.

### Running the MCP Server

```bash
# Run headless browser (default)
cargo run --bin mcp-server

# Run with visible browser (useful for debugging)
cargo run --bin mcp-server -- --headed

# Run on custom port
cargo run --bin mcp-server -- --port 8080

# Connect to existing Chrome instance
cargo run --bin mcp-server -- --ws-endpoint ws://localhost:9222
```

### Command-Line Options

| Option | Description | Default |
|--------|-------------|---------|
| `-H`, `--headed` | Launch browser in headed mode (visible) | false (headless) |
| `--executable-path PATH` | Path to custom browser executable | system default |
| `--cdp-endpoint URL` | CDP endpoint URL for remote browser connection | - |
| `--ws-endpoint URL` | WebSocket endpoint URL for remote browser connection | - |
| `--user-data-dir DIR` | Persistent browser profile directory | - |
| `-t`, `--transport TYPE` | Transport type: stdio, sse, http | stdio |
| `-p`, `--port PORT` | Port for SSE or HTTP transport | 3000 |
| `--sse-path PATH` | SSE endpoint path | /sse |
| `--sse-post-path PATH` | SSE POST message path | /message |
| `--http-path PATH` | HTTP streamable endpoint path | /mcp |
| `--log-file FILE` | Log file path for stdio mode | browser-use-mcp.log |

## Available Tools

The MCP server exposes the following tools:

### Browser Automation Tools (VS Code Integration)

When using this MCP server with VS Code, you can use the integrated browser tools:

| Tool | Description |
|------|-------------|
| `mcp_rmcp_browser_navigate` | Navigate to a URL |
| `mcp_rmcp_browser_snapshot` | Get an ARIA snapshot of the page |
| `mcp_rmcp_browser_scroll` | Scroll the page |
| `mcp_rmcp_browser_click` | Click an element by index or selector |
| `mcp_rmcp_browser_input_fill` | Fill input fields |
| `mcp_rmcp_browser_select` | Select dropdown options |
| `mcp_rmcp_browser_hover` | Hover over elements |
| `mcp_rmcp_browser_press_key` | Press keyboard keys |
| `mcp_rmcp_browser_evaluate` | Execute JavaScript code |
| `mcp_rmcp_browser_screenshot` | Capture screenshots |
| `mcp_rmcp_browser_get_markdown` | Extract page content as markdown |
| `mcp_rmcp_browser_new_tab` | Open a new tab |
| `mcp_rmcp_browser_switch_tab` | Switch between tabs |
| `mcp_rmcp_browser_close_tab` | Close the current tab |
| `mcp_rmcp_browser_go_back` | Navigate back in history |
| `mcp_rmcp_browser_go_forward` | Navigate forward in history |
| `mcp_rmcp_browser_wait` | Wait for elements to appear |

## Test Results

### Environment
- **OS**: Linux (Ubuntu)
- **Browser**: Chromium
- **Rust Version**: Latest stable

### Test Scenarios

#### 1. Navigation and Page Load ✅
```bash
# Command: mcp_rmcp_browser_navigate(url="https://www.google.com")
```
**Result**: Successfully navigated to Google.com and loaded the page.

#### 2. Cookie Consent Handling ✅
```bash
# Command: mcp_rmcp_browser_click(index=120)
```
**Result**: Successfully clicked "Alle akzeptieren" button using DOM index.

#### 3. Scrolling ✅
```bash
# Command: mcp_rmcp_browser_scroll(amount=500)
```
**Result**: Scrolled the page (note: Google's layout may affect scroll behavior).

#### 4. Input Fields ✅
```bash
# Command: mcp_rmcp_browser_input_fill(index=46, text="browser automation with Rust")
```
**Result**: Successfully filled the search input field.

#### 5. Keyboard Actions ✅
```bash
# Command: mcp_rmcp_browser_press_key(key="Enter")
```
**Result**: Successfully pressed Enter to submit the search.

#### 6. DOM Snapshot ✅
```bash
# Command: mcp_rmcp_browser_snapshot()
```
**Result**: Returned YAML-formatted ARIA tree with interactive element counts (55 elements detected).

#### 7. Markdown Extraction ✅
```bash
# Command: mcp_rmcp_browser_get_markdown()
```
**Result**: Successfully extracted page content as markdown.

#### 8. Screenshot Capture ✅
```bash
# Command: mcp_rmcp_browser_screenshot(path="/docs/example_page.png")
```
**Result**: Successfully captured PNG screenshot (18KB).

#### 9. Tab Management ✅
```bash
# List tabs: mcp_rmcp_browser_tab_list()
# Result: {"count": 2, "tab_list": [{"index": 0, ...}, {"index": 1, ...}]}

# Switch tab: mcp_rmcp_browser_switch_tab(index=1)
# Result: Successfully switched to tab 1

# New tab: mcp_rmcp_browser_new_tab(url="https://httpbin.org")
# Result: Opened new tab with specified URL
```

#### 10. Navigation History ✅
```bash
# Go back: mcp_rmcp_browser_go_back()
# Result: Navigated back in history to previous page

# Go forward: mcp_rmcp_browser_go_forward()
# Result: Navigated forward in history
```

#### 11. JavaScript Evaluation ✅
```bash
# Command: mcp_rmcp_browser_evaluate(code="document.title")
```
**Result**: Successfully returned `"Example Domains"`.

#### 12. Click Actions ✅
```bash
# Command: mcp_rmcp_browser_click(index=3)
```
**Result**: Successfully clicked element using DOM index, converted to CSS selector `div > p:nth-child(3) > a`.

### Tools Tested

| Tool | Status | Notes |
|------|--------|-------|
| navigate | ✅ Working | Navigates to URLs successfully |
| snapshot | ✅ Working | Returns YAML ARIA tree with element indices |
| scroll | ✅ Working | Scrolls page by specified amount |
| click | ✅ Working | Supports both CSS selector and DOM index |
| input | ✅ Working | Fills text fields correctly |
| press_key | ✅ Working | Presses keyboard keys as expected |
| get_markdown | ✅ Working | Extracts content using Readability.js |
| screenshot | ✅ Working | Captures PNG screenshots |
| tab_list | ✅ Working | Lists all open tabs with details |
| switch_tab | ✅ Working | Switches between tabs by index |
| new_tab | ✅ Working | Opens new tabs with optional URL |
| go_back | ✅ Working | Navigates back in history |
| go_forward | ✅ Working | Navigates forward in history |
| evaluate | ✅ Working | Executes JavaScript and returns results |
| wait | ⚠️ Partial | Works but may timeout on complex pages |

### Known Limitations

1. **Google Traffic Detection**: Google may detect automated traffic and show CAPTCHA pages
2. **Scroll Behavior**: Some pages may not respond to scroll commands as expected
3. **Wait Tool**: May timeout on pages with dynamic content loading

### Recommendations

1. Use headless mode for production automation
2. Implement retry logic for unreliable network conditions
3. Use DOM indices instead of CSS selectors when page structure is stable
4. Add delays between actions for complex pages
5. Capture screenshots after each major action for debugging

## Playwright MCP Server Test Results

### Environment
- **MCP Server**: local/playwright (HTTP)
- **URL**: http://localhost:11402/mcp
- **Browser**: Chromium

### Test Scenarios

#### 1. Navigation ✅
```bash
# Command: mcp_playwright_browser_navigate(url="https://www.wikipedia.org")
```
**Result**: Successfully navigated to Wikipedia homepage.

#### 2. Search ✅
```bash
# Command: mcp_playwright_browser_type(target="input#searchInput", text="Playwright browser")
# Command: mcp_playwright_browser_press_key(key="Enter")
```
**Result**: Successfully searched for "Playwright browser" and navigated to search results.

#### 3. Direct Navigation ✅
```bash
# Command: mcp_playwright_browser_navigate(url="https://en.wikipedia.org/wiki/Playwright_(software)")
```
**Result**: Successfully navigated directly to Playwright Wikipedia page.

#### 4. Snapshot Extraction ✅
```bash
# Command: mcp_playwright_browser_snapshot()
```
**Result**: Returned comprehensive ARIA snapshot of the page (60KB).

#### 5. Content Extraction ✅
```bash
# Command: mcp_playwright_browser_evaluate(function="() => { return JSON.stringify({...}) }")
```
**Result**: Successfully extracted page content including:
- Title: "Playwright (software) - Wikipedia"
- Heading: "Playwright (software)"
- Introduction and additional content

#### 6. Screenshot Capture ✅
```bash
# Command: mcp_playwright_browser_take_screenshot(type="png")
```
**Result**: Successfully captured PNG screenshot (299KB).

### Tools Tested

| Tool | Status | Notes |
|------|--------|-------|
| navigate | ✅ Working | Navigates to URLs successfully |
| snapshot | ✅ Working | Returns comprehensive ARIA tree |
| type | ✅ Working | Types text into input fields |
| press_key | ✅ Working | Presses keyboard keys as expected |
| evaluate | ✅ Working | Executes JavaScript and returns results |
| take_screenshot | ✅ Working | Captures PNG screenshots |

### Files Created
- `/home/sameer/Shared/Sync/Private/Apps/services/mcp/browser-use-rs/docs/Playwright.md` - Documentation about Playwright
- `/home/sameer/Shared/Sync/Private/Apps/services/mcp/browser-use-rs/docs/Playwright.png` - Screenshot of Playwright Wikipedia page

### Conclusion
The Playwright MCP server is fully functional and provides a rich set of browser automation tools. It successfully navigated to Wikipedia, searched for content, extracted information, and captured screenshots.
