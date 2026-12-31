use std::sync::Arc;

use app::modules::calculator::models::Calculation;
use app::modules::calculator::repositories::calculator_repository::{
    BoxFuture, CalculatorRepository,
};
use app::modules::calculator::services::{CalculatorError, CalculatorService};
use laravel::testing::prelude::*;
use serde_json::json;

struct MockCalculatorRepo;

impl CalculatorRepository for MockCalculatorRepo {
    fn all(&self) -> BoxFuture<'_, laravel::Result<Vec<Calculation>>> {
        Box::pin(async { Ok(vec![]) })
    }

    fn find_by_id(&self, _id: i64) -> BoxFuture<'_, laravel::Result<Option<Calculation>>> {
        Box::pin(async { Ok(None) })
    }

    fn create(
        &self,
        operation: String,
        left_operand: f64,
        right_operand: f64,
        result: f64,
    ) -> BoxFuture<'_, laravel::Result<Calculation>> {
        Box::pin(async move {
            Ok(Calculation {
                id: 1,
                operation,
                left_operand,
                right_operand,
                result,
                created_at: laravel::time::Timestamp::now(),
                updated_at: laravel::time::Timestamp::now(),
                __connection: Default::default(),
            })
        })
    }

    fn delete(&self, _calculation: Calculation) -> BoxFuture<'_, laravel::Result<()>> {
        Box::pin(async { Ok(()) })
    }
}

#[tokio::test]
async fn calculator_service_performs_operations_with_mock_repo() {
    let service = CalculatorService::new(Arc::new(MockCalculatorRepo));

    let added = service.calculate("add", 10.0, 5.0).await.unwrap();
    assert_eq!(added.result, 15.0);

    let sub = service.calculate("subtract", 10.0, 3.0).await.unwrap();
    assert_eq!(sub.result, 7.0);

    let mul = service.calculate("multiply", 4.0, 2.5).await.unwrap();
    assert_eq!(mul.result, 10.0);

    let div = service.calculate("divide", 9.0, 3.0).await.unwrap();
    assert_eq!(div.result, 3.0);

    let div_zero = service.calculate("divide", 9.0, 0.0).await;
    assert!(matches!(div_zero, Err(CalculatorError::DivisionByZero)));

    let bad_op = service.calculate("modulo", 9.0, 2.0).await;
    assert!(matches!(
        bad_op,
        Err(CalculatorError::UnsupportedOperation(_))
    ));
}

#[laravel::test]
async fn calculator_api_creates_lists_shows_and_deletes_calculations(app: Application) {
    let response = app
        .post("/api/calculations")
        .json(&json!({
            "operation": "add",
            "left_operand": 12.0,
            "right_operand": 8.0
        }))
        .await;

    response.assert_created();
    response.assert_json_path("success", json!(true));
    response.assert_json_path("data.result", json!(20.0));

    let id = response.json()["data"]["id"].as_u64().unwrap();

    let list_response = app.get("/api/calculations").await;
    list_response.assert_ok();
    list_response.assert_json_path("success", json!(true));

    let show_response = app.get(&format!("/api/calculations/{id}")).await;
    show_response.assert_ok();
    show_response.assert_json_path("data.operation", json!("add"));

    let delete_response = app.delete(&format!("/api/calculations/{id}")).await;
    delete_response.assert_ok();
    delete_response.assert_json_path("success", json!(true));
}

#[laravel::test]
async fn calculator_api_rejects_division_by_zero(app: Application) {
    let response = app
        .post("/api/calculations")
        .json(&json!({
            "operation": "divide",
            "left_operand": 10.0,
            "right_operand": 0.0
        }))
        .await;

    response.assert_unprocessable();
    response.assert_json_path("success", json!(false));
}
