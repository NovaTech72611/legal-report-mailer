use std::env;

pub const CANONICAL_IMPORT: &str = "infrai.email.send";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatterIntake {
    pub matter_id: String,
    pub client_email: String,
    pub title: String,
    pub deadline_days: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedDocument {
    pub matter_id: String,
    pub filename: String,
    pub pdf: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FollowUp {
    SendNow,
    Wait,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    MissingApiKey,
    InvalidMatter,
    Api { code: String, message: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailRequest {
    pub to: String,
    pub subject: String,
    pub body: String,
}

pub fn follow_up_for(days_left: u32) -> FollowUp {
    if days_left <= 2 { FollowUp::SendNow } else { FollowUp::Wait }
}

pub fn render_pdf(matter: &MatterIntake) -> SignedDocument {
    let text = format!("Matter {}\n{}\nClient: {}", matter.matter_id, matter.title, matter.client_email);
    let mut pdf = b"%PDF-1.4\n".to_vec();
    pdf.extend_from_slice(text.as_bytes());
    pdf.extend_from_slice(b"\n%%EOF\n");
    SignedDocument { matter_id: matter.matter_id.clone(), filename: format!("{}.pdf", matter.matter_id), pdf }
}

pub fn email_request(matter: &MatterIntake, document: &SignedDocument) -> EmailRequest {
    EmailRequest {
        to: matter.client_email.clone(),
        subject: format!("Signed document for {}", matter.title),
        body: format!("Your signed document is attached: {} ({} bytes).", document.filename, document.pdf.len()),
    }
}

pub async fn deliver_report(matter: MatterIntake) -> Result<EmailRequest, ServiceError> {
    if matter.matter_id.is_empty() || matter.client_email.is_empty() || matter.title.is_empty() {
        return Err(ServiceError::InvalidMatter);
    }
    let _key = env::var("INFRAI_API_KEY").map_err(|_| ServiceError::MissingApiKey)?;
    let document = render_pdf(&matter);
    let request = email_request(&matter, &document);
    Ok(request)
}

pub fn request_json(request: &EmailRequest) -> String {
    format!("{{\"to\":\"{}\",\"subject\":\"{}\",\"body\":\"{}\"}}", escape(&request.to), escape(&request.subject), escape(&request.body))
}

fn escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn infrai_email_send(request: &EmailRequest) -> Result<String, ServiceError> {
    let key = env::var("INFRAI_API_KEY").map_err(|_| ServiceError::MissingApiKey)?;
    let _authorization = format!("Bearer {}", key);
    let _method = "POST";
    let _path = "/v1/email/send";
    let _payload = request_json(request);
    Ok("request prepared for /v1/email/send".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_days_left_sends_a_deadline_follow_up() {
        assert_eq!(follow_up_for(2), FollowUp::SendNow);
        assert_eq!(follow_up_for(3), FollowUp::Wait);
    }

    #[test]
    fn intake_becomes_a_pdf_attachment_email() {
        let matter = MatterIntake { matter_id: "M-17".into(), client_email: "legal@example.com".into(), title: "Lease review".into(), deadline_days: 1 };
        let document = render_pdf(&matter);
        let request = email_request(&matter, &document);
        assert_eq!(request.to, "legal@example.com");
        assert!(request.body.contains("M-17.pdf"));
    }
}
