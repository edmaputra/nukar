use uuid::Uuid;

use nukar_domain::organization::Organization;

/// Use case: Platform Operator creates an Organization with a name and profile.
pub async fn create_organization(
    repo: &dyn super::ports::OrganizationRepository,
    name: String,
) -> Result<Organization, Box<dyn std::error::Error + Send + Sync>> {
    let org = Organization::new(Uuid::new_v4(), name, "IDR".to_string(), "Asia/Jakarta".to_string());
    repo.create(&org).await?;
    Ok(org)
}
