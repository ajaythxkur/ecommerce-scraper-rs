# ecommerce-scraper-rs

A Rust-based ecommerce product scraper built with Thirtyfour (Selenium WebDriver) that extracts product details and exports them to CSV.

## Features

- Product scraping with Selenium
- Extracts product title, URL, image URL, and description
- Handles pagination
- CSV export
- Async runtime using Tokio

## Usage

### Start Selenium

```bash
docker run -d --name selenium --platform linux/amd64 -p 4444:4444 -p 7900:7900 selenium/standalone-chrome:4.21.0
```

### Run Scraper

```bash
cargo run <query>
```

## Output

The scraper generates a CSV file containing:

* Product Title
* Product URL
* Image URL
* Description
* Additional Information
