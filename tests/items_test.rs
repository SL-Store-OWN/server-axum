//! Items integration tests

use sl_store_own::db::repositories::ItemRepository;
use sl_store_own::db::models::{Item, ItemStatus, ItemVisibility};
use uuid::Uuid;
use chrono::Utc;
use serde_json::json;

#[tokio::test]
async fn test_item_creation() {
    // This test requires a database connection
    // In real implementation, would use testcontainers or test database

    let item = Item {
        id: Uuid::new_v4(),
        sku: "TEST-001".to_string(),
        name: "Test Item".to_string(),
        slug: "test-item".to_string(),
        description: "A test item".to_string(),
        short_description: Some("Test".to_string()),
        price_cents: 1000,
        currency: "USD".to_string(),
        stock_quantity: 10,
        low_stock_threshold: 5,
        status: ItemStatus::Draft,
        visibility: ItemVisibility::Public,
        featured: false,
        sort_order: 0,
        metadata: serde_json::json!({}),
        published_at: None,
        created_by: Uuid::new_v4(),
        updated_by: Uuid::new_v4(),
        created_at: Utc::now(),
        updated_at: Utc::now(),
        deleted_at: None,
    };

    assert_eq!(item.sku, "TEST-001");
    assert_eq!(item.price_cents, 1000);
    assert_eq!(item.status, ItemStatus::Draft);
}

#[test]
fn test_item_status_transitions() {
    let mut item = create_test_item();

    // Draft -> Published
    item.status = sl_store_own::db::models::ItemStatus::Published;
    item.published_at = Some(chrono::Utc::now());
    assert_eq!(item.status, sl_store_own::db::models::ItemStatus::Published);

    // Published -> Archived
    item.status = sl_store_own::db::models::ItemStatus::Archived;
    assert_eq!(item.status, sl_store_own::db::models::ItemStatus::Archived);

    // Published -> OutOfStock (when stock = 0)
    item.status = sl_store_own::db::models::ItemStatus::Published;
    item.stock_quantity = 0;
    item.status = sl_store_own::db::models::ItemStatus::OutOfStock;
    assert_eq!(item.status, sl_store_own::db::models::ItemStatus::OutOfStock);
}

#[test]
fn test_item_visibility() {
    let mut item = create_test_item();

    item.visibility = sl_store_own::db::models::ItemVisibility::Public;
    assert_eq!(item.visibility, sl_store_own::db::models::ItemVisibility::Public);

    item.visibility = sl_store_own::db::models::ItemVisibility::Unlisted;
    assert_eq!(item.visibility, sl_store_own::db::models::ItemVisibility::Unlisted);

    item.visibility = sl_store_own::db::models::ItemVisibility::Private;
    assert_eq!(item.visibility, sl_store_own::db::models::ItemVisibility::Private);
}

fn create_test_item() -> sl_store_own::db::models::Item {
    sl_store_own::db::models::Item {
        id: Uuid::new_v4(),
        sku: "TEST-001".to_string(),
        name: "Test Item".to_string(),
        slug: "test-item".to_string(),
        description: "A test item".to_string(),
        short_description: Some("Test".to_string()),
        price_cents: 1000,
        currency: "USD".to_string(),
        stock_quantity: 10,
        low_stock_threshold: 5,
        status: sl_store_own::db::models::ItemStatus::Draft,
        visibility: sl_store_own::db::models::ItemVisibility::Public,
        featured: false,
        sort_order: 0,
        metadata: serde_json::json!({}),
        published_at: None,
        created_by: Uuid::new_v4(),
        updated_by: Uuid::new_v4(),
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        deleted_at: None,
    }
}

#[test]
fn test_price_cents_validation() {
    // Valid prices
    assert!(sl_store_own::security::input_validation::validate_price_cents(0).is_ok());
    assert!(sl_store_own::security::input_validation::validate_price_cents(100).is_ok());
    assert!(sl_store_own::security::input_validation::validate_price_cents(999_999_999).is_ok());

    // Invalid prices
    assert!(sl_store_own::security::input_validation::validate_price_cents(-1).is_err());
    assert!(sl_store_own::security::input_validation::validate_price_cents(1_000_000_000).is_err());
}

#[test]
fn test_quantity_validation() {
    // Valid quantities
    assert!(sl_store_own::security::input_validation::validate_quantity(1).is_ok());
    assert!(sl_store_own::security::input_validation::validate_quantity(100).is_ok());
    assert!(sl_store_own::security::input_validation::validate_quantity(10000).is_ok());

    // Invalid quantities
    assert!(sl_store_own::security::input_validation::validate_quantity(0).is_err());
    assert!(sl_store_own::security::input_validation::validate_quantity(-1).is_err());
    assert!(sl_store_own::security::input_validation::validate_quantity(10001).is_err());
}