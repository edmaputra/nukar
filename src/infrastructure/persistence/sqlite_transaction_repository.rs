use async_trait::async_trait;
use sqlx::{SqlitePool, Row};
use anyhow::Result;

use crate::domain::{
    entities::{Transaction, TransactionItem, PaymentMethod, TransactionStatus},
    repositories::TransactionRepository,
};

pub struct SqliteTransactionRepository {
    pool: SqlitePool,
}

impl SqliteTransactionRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TransactionRepository for SqliteTransactionRepository {
    async fn create(&self, transaction: Transaction) -> Result<Transaction> {
        let mut tx = self.pool.begin().await?;

        // Insert main transaction
        sqlx::query!(
            r#"
            INSERT INTO transactions (
                id, reference_number, subtotal, tax, discount, total_amount,
                payment_method, payment_amount, change_amount, status,
                cashier_id, notes, created_at, updated_at
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            transaction.id,
            transaction.reference_number,
            transaction.subtotal,
            transaction.tax,
            transaction.discount,
            transaction.total_amount,
            match transaction.payment_method {
                PaymentMethod::Cash => "Cash",
                PaymentMethod::Card => "Card",
                PaymentMethod::Digital => "Digital",
            },
            transaction.payment_amount,
            transaction.change_amount,
            match transaction.status {
                TransactionStatus::Draft => "Draft",
                TransactionStatus::Pending => "Pending",
                TransactionStatus::Completed => "Completed",
                TransactionStatus::Cancelled => "Cancelled",
                TransactionStatus::Refunded => "Refunded",
            },
            transaction.cashier_id,
            transaction.notes,
            transaction.created_at,
            transaction.updated_at,
        )
        .execute(&mut *tx)
        .await?;

        // Insert transaction items
        for item in &transaction.items {
            sqlx::query!(
                r#"
                INSERT INTO transaction_items (
                    id, transaction_id, product_id, quantity,
                    price_at_time, subtotal, created_at
                )
                VALUES (?, ?, ?, ?, ?, ?, ?)
                "#,
                item.id,
                item.transaction_id,
                item.product_id,
                item.quantity,
                item.price_at_time,
                item.subtotal,
                item.created_at,
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(transaction)
    }

    async fn update(&self, transaction: Transaction) -> Result<Transaction> {
        let mut tx = self.pool.begin().await?;

        // Update main transaction
        sqlx::query!(
            r#"
            UPDATE transactions
            SET reference_number = ?,
                subtotal = ?,
                tax = ?,
                discount = ?,
                total_amount = ?,
                payment_method = ?,
                payment_amount = ?,
                change_amount = ?,
                status = ?,
                notes = ?,
                updated_at = ?
            WHERE id = ?
            "#,
            transaction.reference_number,
            transaction.subtotal,
            transaction.tax,
            transaction.discount,
            transaction.total_amount,
            match transaction.payment_method {
                PaymentMethod::Cash => "Cash",
                PaymentMethod::Card => "Card",
                PaymentMethod::Digital => "Digital",
            },
            transaction.payment_amount,
            transaction.change_amount,
            match transaction.status {
                TransactionStatus::Draft => "Draft",
                TransactionStatus::Pending => "Pending",
                TransactionStatus::Completed => "Completed",
                TransactionStatus::Cancelled => "Cancelled",
                TransactionStatus::Refunded => "Refunded",
            },
            transaction.notes,
            transaction.updated_at,
            transaction.id,
        )
        .execute(&mut *tx)
        .await?;

        // Delete old items
        sqlx::query!("DELETE FROM transaction_items WHERE transaction_id = ?", transaction.id)
            .execute(&mut *tx)
            .await?;

        // Insert updated items
        for item in &transaction.items {
            sqlx::query!(
                r#"
                INSERT INTO transaction_items (
                    id, transaction_id, product_id, quantity,
                    price_at_time, subtotal, created_at
                )
                VALUES (?, ?, ?, ?, ?, ?, ?)
                "#,
                item.id,
                item.transaction_id,
                item.product_id,
                item.quantity,
                item.price_at_time,
                item.subtotal,
                item.created_at,
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(transaction)
    }

    async fn delete(&self, id: &str) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        // Delete items first due to foreign key constraint
        sqlx::query!("DELETE FROM transaction_items WHERE transaction_id = ?", id)
            .execute(&mut *tx)
            .await?;

        // Delete main transaction
        sqlx::query!("DELETE FROM transactions WHERE id = ?", id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }

    async fn find_by_id(&self, id: &str) -> Result<Option<Transaction>> {
        let transaction = sqlx::query!(
            r#"
            SELECT id, reference_number, subtotal, tax, discount, total_amount,
                   payment_method, payment_amount, change_amount, status,
                   cashier_id, notes, created_at, updated_at
            FROM transactions
            WHERE id = ?
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        if let Some(t) = transaction {
            let items = sqlx::query!(
                r#"
                SELECT id, transaction_id, product_id, quantity,
                       price_at_time, subtotal, created_at
                FROM transaction_items
                WHERE transaction_id = ?
                "#,
                id
            )
            .fetch_all(&self.pool)
            .await?;

            Ok(Some(Transaction {
                id: t.id,
                reference_number: t.reference_number,
                items: items
                    .into_iter()
                    .map(|i| TransactionItem {
                        id: i.id,
                        transaction_id: i.transaction_id,
                        product_id: i.product_id,
                        quantity: i.quantity,
                        price_at_time: i.price_at_time,
                        subtotal: i.subtotal,
                        created_at: i.created_at,
                    })
                    .collect(),
                subtotal: t.subtotal,
                tax: t.tax,
                discount: t.discount,
                total_amount: t.total_amount,
                payment_method: match t.payment_method.as_str() {
                    "Cash" => PaymentMethod::Cash,
                    "CreditCard" => PaymentMethod::CreditCard,
                    "DebitCard" => PaymentMethod::DebitCard,
                    _ => PaymentMethod::DigitalWallet,
                },
                payment_amount: t.payment_amount,
                change_amount: t.change_amount,
                status: match t.status.as_str() {
                    "Draft" => TransactionStatus::Draft,
                    "Pending" => TransactionStatus::Pending,
                    "Completed" => TransactionStatus::Completed,
                    "Cancelled" => TransactionStatus::Cancelled,
                    _ => TransactionStatus::Refunded,
                },
                cashier_id: t.cashier_id,
                customer_id: t.customer_id,
                notes: t.notes,
                created_at: t.created_at,
                updated_at: t.updated_at,
            }))
        } else {
            Ok(None)
        }
    }

    async fn find_by_reference(&self, reference: &str) -> Result<Option<Transaction>> {
        let transaction = sqlx::query!(
            r#"
            SELECT id
            FROM transactions
            WHERE reference_number = ?
            "#,
            reference
        )
        .fetch_optional(&self.pool)
        .await?;

        if let Some(t) = transaction {
            self.find_by_id(&t.id).await
        } else {
            Ok(None)
        }
    }

    async fn find_by_cashier(&self, cashier_id: &str) -> Result<Vec<Transaction>> {
        let transactions = sqlx::query!(
            r#"
            SELECT id
            FROM transactions
            WHERE cashier_id = ?
            ORDER BY created_at DESC
            "#,
            cashier_id
        )
        .fetch_all(&self.pool)
        .await?;

        let mut result = Vec::new();
        for t in transactions {
            if let Some(transaction) = self.find_by_id(&t.id).await? {
                result.push(transaction);
            }
        }

        Ok(result)
    }

    async fn find_by_date_range(
        &self,
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
    ) -> Result<Vec<Transaction>> {
        let transactions = sqlx::query!(
            r#"
            SELECT id
            FROM transactions
            WHERE created_at BETWEEN ? AND ?
            ORDER BY created_at DESC
            "#,
            start,
            end
        )
        .fetch_all(&self.pool)
        .await?;

        let mut result = Vec::new();
        for t in transactions {
            if let Some(transaction) = self.find_by_id(&t.id).await? {
                result.push(transaction);
            }
        }

        Ok(result)
    }

    async fn find_by_status(&self, status: &[TransactionStatus]) -> Result<Vec<Transaction>> {
        let status_strings: Vec<String> = status
            .iter()
            .map(|s| match s {
                TransactionStatus::Draft => "Draft",
                TransactionStatus::Pending => "Pending",
                TransactionStatus::Completed => "Completed",
                TransactionStatus::Cancelled => "Cancelled",
                TransactionStatus::Refunded => "Refunded",
            })
            .map(String::from)
            .collect();

        let placeholders = std::iter::repeat("?")
            .take(status.len())
            .collect::<Vec<_>>()
            .join(",");

        let query = format!(
            r#"
            SELECT id
            FROM transactions
            WHERE status IN ({})
            ORDER BY created_at DESC
            "#,
            placeholders
        );

        let mut query = sqlx::query(&query);
        for status in status_strings {
            query = query.bind(status);
        }

        let transactions = query.fetch_all(&self.pool).await?;

        let mut result = Vec::new();
        for t in transactions {
            let id: String = t.get(0);
            if let Some(transaction) = self.find_by_id(&id).await? {
                result.push(transaction);
            }
        }

        Ok(result)
    }

    async fn find_active_by_cashier(&self, cashier_id: &str) -> Result<Option<Transaction>> {
        let transaction = sqlx::query!(
            r#"
            SELECT id
            FROM transactions
            WHERE cashier_id = ? AND status IN ('Draft', 'Pending')
            ORDER BY created_at DESC
            LIMIT 1
            "#,
            cashier_id
        )
        .fetch_optional(&self.pool)
        .await?;

        if let Some(t) = transaction {
            self.find_by_id(&t.id).await
        } else {
            Ok(None)
        }
    }
}
