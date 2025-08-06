use {
    crate::orders::{Order, OrderWrapper},
    derive_more::From,
    serde::{Deserialize, Serialize},
};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
#[serde(transparent)]
pub struct ProductCode(pub String);

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone, Copy)]
#[serde(transparent)]
pub struct AddressBookId(pub i64);

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone, Copy)]
#[serde(transparent)]
pub struct ProductId(pub i64);

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateAddressBook {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address2: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub province: Option<String>,
    pub country: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AddressBookRef {
    Id { addressbook_id: AddressBookId },
    Addr { addressbook: CreateAddressBook },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ProductRef {
    Id { product_id: ProductId },
    Code { product_code: ProductCode },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrderProduct {
    #[serde(flatten)]
    pub product: ProductRef,
    pub quantity: u32,
    #[serde(flatten)]
    pub destination: AddressBookRef,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RootAddress {
    Id { addressbook_id: AddressBookId },
    Addr { addressbook: CreateAddressBook },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateOrderRequest {
    #[serde(skip_serializing_if = "Option::is_none", flatten)]
    pub address: Option<RootAddress>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_order_reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments_customer: Option<String>,
    pub order_products: Vec<OrderProduct>,
}

#[derive(Debug, From)]
pub enum CreateOrderError {
    Reqwest(reqwest::Error),
    Deserialization(serde_json::Error),
}

pub fn create_order(
    username: &str,
    token: &str,
    order: &CreateOrderRequest,
) -> Result<Order, CreateOrderError> {
    let wrapper: OrderWrapper = reqwest::blocking::Client::new()
        .post("https://www.bigecommercewebsite.com/api_customer/orders")
        .basic_auth(username, Some(token))
        .json(order)
        .send()?
        .json()?;
    Ok(wrapper.order)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn serialize_request() {
        let json_str = include_str!("create_request.json");
        let req: CreateOrderRequest = serde_json::from_str(json_str).unwrap();
        let serialized = serde_json::to_value(&req).unwrap();
        let expected: Value = serde_json::from_str(json_str).unwrap();
        assert_eq!(serialized, expected);
    }

    #[test]
    fn deserialize_response() {
        let json_str = include_str!("orders/orders.json");
        let res: Vec<OrderWrapper> = serde_json::from_str(json_str).unwrap();
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].order.id.0, "B2B111");
    }
}
