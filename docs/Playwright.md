# Playwright (software)

## Overview
Playwright is an open-source automation library for browser testing and web scraping developed by Microsoft and launched on 31 January 2020, which has since become popular among programmers and web developers.

## Key Features
- Cross-browser automation (Chromium, Firefox, WebKit)
- Support for branded browsers (Chrome, Edge)
- Single API for all browsers
- Network interception
- Multiple browser contexts
- Automatic waiting to reduce test flakiness

## Supported Languages
- JavaScript/TypeScript
- Python
- C#
- Java

## @playwright/test
@playwright/test is a test runner with Jest-like assertions developed and maintained by the Playwright team. It provides:
- Browser-specific tests
- Parallel test execution
- Rich browser context options
- Snapshot testing
- Automatic retries

## History
Playwright was announced by Microsoft in January 2020. It was developed to address the need for a unified API for cross-browser testing and to overcome limitations in existing tools like Puppeteer, Cypress and Selenium.

## Usage Example
```javascript
const { chromium } = require('playwright');

const browser = await chromium.launch();
const page = await browser.newPage();
await page.goto('https://example.com');
await page.screenshot({ path: 'example.png' });
await browser.close();
```

## Resources
- Official website: https://playwright.dev
- GitHub: https://github.com/microsoft/playwright
- Documentation: https://playwright.dev/docs/intro

Source: Wikipedia - Playwright (software)
