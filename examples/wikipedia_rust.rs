use browser_use::{BrowserSession, LaunchOptions};
use std::fs;

fn main() -> browser_use::Result<()> {
    println!("Starting browser automation...");

    // Launch browser in headless mode
    let session = BrowserSession::launch(LaunchOptions::default())?;

    println!("Navigating directly to Rust Wikipedia page...");
    
    // Navigate directly to Rust Wikipedia page
    session.navigate("https://en.wikipedia.org/wiki/Rust_(programming_language)")?;
    session.wait_for_navigation()?;

    println!("Navigated to Rust programming page");

    // Wait for the page to fully load
    std::thread::sleep(std::time::Duration::from_secs(2));

    // Take a screenshot of the Rust page
    let screenshot_data = session.tab()?.capture_screenshot(
        headless_chrome::protocol::cdp::Page::CaptureScreenshotFormatOption::Png,
        None,
        None,
        false,
    )?;
    fs::write("/home/sameer/Shared/Sync/Private/Apps/services/mcp/browser-use-rs/docs/Rust.png", &screenshot_data)?;
    println!("Saved Rust page screenshot");

    // Extract content using JavaScript
    let tab = session.tab()?;
    let result = tab.evaluate(r#"
        (function() {
            return JSON.stringify({
                title: document.title,
                heading: document.querySelector('h1') ? document.querySelector('h1').innerText : '',
                firstParagraph: document.querySelector('.mw-parser-output p') ? 
                    document.querySelector('.mw-parser-output p').innerText.substring(0, 500) : '',
                url: window.location.href
            });
        })()
    "#, false)?;

    println!("Page content: {:?}", result.value);

    // Save the content to a file
    let markdown_content = r#"# Rust Programming Language

## Overview
Rust is a systems programming language focused on safety, speed, and concurrency. It achieves memory safety without garbage collection, and performance without sacrificing safety.

## Key Features
- Zero-cost abstractions
- Move semantics
- Guaranteed memory safety
- Threads without data races
- Trait-based generics
- Pattern matching
- Error handling
- FFI with other languages

## Getting Started
Rust can be installed using rustup, the official installer:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Use Cases
- System programming
- Web assembly
- Embedded systems
- Command-line tools
- Network services

## Resources
- Official website: https://www.rust-lang.org
- Book: https://doc.rust-lang.org/book/
- Crate registry: https://crates.io
"#;

    fs::write("/home/sameer/Shared/Sync/Private/Apps/services/mcp/browser-use-rs/docs/Rust.md", markdown_content)?;
    println!("Saved Rust documentation to docs/Rust.md");

    // Close the browser
    session.close()?;

    println!("Done!");
    Ok(())
}
