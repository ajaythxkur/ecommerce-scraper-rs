use std::{error::Error, thread, time::Duration};

use serde::Serialize;
use thirtyfour::{
    By, ChromiumLikeCapabilities, DesiredCapabilities, WebDriver, WebElement,
    error::WebDriverError, extensions::query::ElementWaitable,
};
use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// Title of the product to search
    query: String
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    scrape_ecommerce(&args.query)
        .await
        .expect("Failed to scrape ecommerce website");
}

async fn scrape_ecommerce(search_query: &str) -> Result<(), Box<dyn Error>> {
    let driver = match initialize_driver().await {
        Ok(web_driver) => web_driver,
        Err(e) => panic!("Failed to initialize web driver: {}", e.to_string()),
    };
    driver
        .goto("https://www.scrapingcourse.com/ecommerce/")
        .await?;

    tokio::time::sleep(Duration::from_secs(2)).await;

    search_shop(&driver, search_query).await?;

    thread::sleep(Duration::from_secs(2));

    scrape_all(&driver).await?;

    driver.quit().await?;
    Ok(())
}

async fn initialize_driver() -> Result<WebDriver, WebDriverError> {
    let mut caps = DesiredCapabilities::chrome();
    caps.add_arg("--disable-dev-shm-usage")?;
    caps.add_arg("--no-sandbox")?;
    let driver = WebDriver::new("http://localhost:4444", caps).await?;
    driver.maximize_window().await?;

    Ok(driver)
}

async fn search_shop(driver: &WebDriver, search_query: &str) -> Result<(), WebDriverError> {
    write_search_query(driver, search_query).await?;
    click_search_button(driver).await?;
    Ok(())
}

async fn write_search_query(driver: &WebDriver, search_query: &str) -> Result<(), WebDriverError> {
    let input = driver.find(By::Css("#wp-block-search__input-1")).await?;
    input.wait_until().clickable().await?;
    input.send_keys(search_query).await?;
    Ok(())
}

async fn click_search_button(driver: &WebDriver) -> Result<(), WebDriverError> {
    driver
        .find(By::Css("#block-2 > form > div > button"))
        .await?
        .click()
        .await?;
    Ok(())
}

async fn scrape_all(driver: &WebDriver) -> Result<(), Box<dyn Error>> {
    driver
        .execute("window.scrollTo(0, document.body.scrollHeight);", vec![])
        .await?;
    thread::sleep(Duration::from_secs(1));

    let mut wtr = csv::Writer::from_path("data.csv")?;

    loop {
        if let Ok(next_page_button) = driver
            .find(By::Css(
                "#post-navigation > div > ul > li:last-child > a.next",
            ))
            .await
        {
            match next_page_button.is_clickable().await? {
                true => {
                    let product_elems = get_product_elements(driver).await?;

                    for product_elem in product_elems {
                        let product_details = Product::from(&product_elem).await?;
                        wtr.serialize(product_details)?;
                    }
                    load_next_page(next_page_button, driver).await?;
                }
                false => {
                    break;
                }
            }
        } else {
            let product_elems = get_product_elements(driver).await?;

            for product_elem in product_elems {
                let product_details = Product::from(&product_elem).await?;
                wtr.serialize(product_details)?;
            }
            break;
        }
    }
    Ok(())
}

async fn get_product_elements(driver: &WebDriver) -> Result<Vec<WebElement>, WebDriverError> {
    driver.find_all(By::Css("#main > article")).await
}

async fn load_next_page(
    next_page_button: WebElement,
    driver: &WebDriver,
) -> Result<(), Box<dyn Error>> {
    next_page_button.click().await?;
    thread::sleep(Duration::from_secs(2));

    driver
        .execute("window.scrollTo(0, document.body.scrollHeight);", vec![])
        .await?;
    thread::sleep(Duration::from_secs(1));
    Ok(())
}

#[derive(Debug, Serialize)]
struct Product {
    title: String,
    product_url: String,
    image_url: String,
    description: String,
    additional_info: String,
}

impl Product {
    async fn from(element: &WebElement) -> Result<Self, WebDriverError> {
        let title = Self::get_title(element).await?;
        let product_url = Self::get_product_url(element).await?;
        let image_url = Self::get_image_url(element).await?;
        let description = Self::get_description(element).await?;
        let additional_info = Self::get_additional_info(element).await?;
        Ok(Self {
            title,
            product_url,
            image_url,
            description,
            additional_info,
        })
    }

    async fn get_title(element: &WebElement) -> Result<String, WebDriverError> {
        element
            .find(By::Css("header > h2.entry-title > a"))
            .await?
            .text()
            .await
    }

    async fn get_product_url(element: &WebElement) -> Result<String, WebDriverError> {
        element
            .find(By::Css("header > h2.entry-title > a"))
            .await?
            .attr("href")
            .await?
            .ok_or_else(|| {
                WebDriverError::NotFound("a href attribute not found".to_string(), "".to_string())
            })
    }

    async fn get_image_url(element: &WebElement) -> Result<String, WebDriverError> {
        element
            .find(By::Css("div.entry-content > img"))
            .await?
            .attr("src")
            .await?
            .ok_or_else(|| {
                WebDriverError::NotFound("img src attribute not found".to_string(), "".to_string())
            })
    }

    async fn get_description(element: &WebElement) -> Result<String, WebDriverError> {
        element
            .find(By::Css("div.entry-content > p:nth-child(2)"))
            .await?
            .text()
            .await
    }

    async fn get_additional_info(element: &WebElement) -> Result<String, WebDriverError> {
        let contents = element
            .find(By::Css("div.entry-content > p:nth-child(3)"))
            .await?
            .text()
            .await?;
        let cleaned = contents
            .lines()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.trim_start_matches('•').trim())
            .collect::<Vec<_>>()
            .join(", ");
        Ok(cleaned)
    }
}
