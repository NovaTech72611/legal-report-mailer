use legal_report_mailer::{deliver_report, follow_up_for, infrai_email_send, request_json, MatterIntake};

fn block_on<T>(future: impl std::future::Future<Output = T>) -> T {
    let waker = std::task::Waker::noop();
    let mut context = std::task::Context::from_waker(waker);
    let mut future = Box::pin(future);
    loop {
        match future.as_mut().poll(&mut context) {
            std::task::Poll::Ready(value) => return value,
            std::task::Poll::Pending => std::thread::yield_now(),
        }
    }
}

fn main() {
    let recipient = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: legal-report-mailer <recipient>");
        std::process::exit(2);
    });
    let matter = MatterIntake { matter_id: "M-17".into(), client_email: recipient, title: "Lease review".into(), deadline_days: 2 };
    let follow_up = follow_up_for(matter.deadline_days);
    let report = block_on(deliver_report(matter)).expect("valid matter and INFRAI_API_KEY");
    println!("follow-up: {:?}\nemail request: {}", follow_up, request_json(&report));
    match infrai_email_send(&report) {
        Ok(message) => println!("{}", message),
        Err(error) => eprintln!("delivery setup: {:?}", error),
    }
}
