use async_trait::async_trait;
use anyhow::Result;
use std::sync::Arc; 

use crate::domain::{
    entities::Product,
    repositories::{ProductRepository},
    usecases::{CreateProduct, UpdateProduct, DeleteProduct, GetProduct},
};

pub struct ProductManagementService {
    product_repository: Arc<dyn ProductRepository>,
}

impl ProductManagementService {
    pub fn new(product_repository: Arc<dyn ProductRepository>) -> Self {
        Self { product_repository }
    }
}

#[async_trait]
impl CreateProduct for ProductManagementService {
    async fn execute(&self, code: String, name: String, description: Option<String>) -> Result<Product> {
        // Business validation
        self.validate_product_data(&code, &name)?;
        
        // Check uniqueness
        if let Ok(Some(_)) = self.product_repository.find_by_code(&code).await {
            return Err(anyhow::anyhow!("Product with code '{}' already exists", code));
        }
        
        let product = Product::new(code, name, description);
        let created_product = self.product_repository.create(product).await?;
        
        Ok(created_product)
    }
}

#[async_trait]
impl UpdateProduct for ProductManagementService {
    async fn execute(&self, id: String, code: Option<String>, name: Option<String>, description: Option<String>) -> Result<Product> {
        let mut product = self.product_repository.find_by_id(&id).await?
            .ok_or_else(|| anyhow::anyhow!("Product not found"))?;
        
        // Validate if new data is provided
        if let Some(ref new_code) = code {
            if new_code.trim().is_empty() {
                return Err(anyhow::anyhow!("Product code cannot be empty"));
            }
            // Check code uniqueness if different from current
            if new_code != &product.code {
                if let Ok(Some(_)) = self.product_repository.find_by_code(new_code).await {
                    return Err(anyhow::anyhow!("Product with code '{}' already exists", new_code));
                }
            }
        }
        
        if let Some(ref new_name) = name {
            if new_name.trim().is_empty() {
                return Err(anyhow::anyhow!("Product name cannot be empty"));
            }
        }
        
        if let Some(code) = code {
            product.code = code;
        }
        if let Some(name) = name {
            product.name = name;
        }
        product.description = description;
        product.updated_at = chrono::Utc::now();

        self.product_repository.update(product).await
    }
}

#[async_trait]
impl DeleteProduct for ProductManagementService {
    async fn execute(&self, id: String) -> Result<()> {
        // Check if product exists
        if self.product_repository.find_by_id(&id).await?.is_none() {
            return Err(anyhow::anyhow!("Product not found"));
        }
        
        self.product_repository.delete(&id).await
    }
}

#[async_trait]
impl GetProduct for ProductManagementService {
    async fn by_id(&self, id: String) -> Result<Option<Product>> {
        self.product_repository.find_by_id(&id).await
    }

    async fn by_code(&self, code: String) -> Result<Option<Product>> {
        if code.trim().is_empty() {
            return Err(anyhow::anyhow!("Product code cannot be empty"));
        }
        self.product_repository.find_by_code(&code).await
    }

    async fn all(&self) -> Result<Vec<Product>> {
        self.product_repository.find_all().await
    }
}

impl ProductManagementService {
    /// ✅ GOOD: Extract common validation logic
    fn validate_product_data(&self, code: &str, name: &str) -> Result<()> {
        if name.trim().is_empty() {
            return Err(anyhow::anyhow!("Product name cannot be empty"));
        }
        
        if code.trim().is_empty() {
            return Err(anyhow::anyhow!("Product code cannot be empty"));
        }
        
        Ok(())
    }
}
