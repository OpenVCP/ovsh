slint::include_modules!();

use std::rc::Rc;
use std::cell::RefCell;

const STEPS: [&str; 14] = [
    "Welcome", "License", "Hardware", "Storage", "Regional", "Administrator",
    "Network", "Deployment", "Cluster", "Summary", "Installation", "Completed",
    "Recovery", "Help",
];

fn page_description(step: &str) -> (&'static str, &'static str) {
    match step {
        "Welcome" => ("Welcome to the OpenVCP OS installation wizard.", "Prepare this node using the guided installation steps."),
        "License" => ("License Agreement", "Review the license shipped with this appliance before continuing."),
        "Hardware" => ("Hardware Detection and Validation", "Detecting CPU, memory, virtualization, storage and network capabilities."),
        "Storage" => ("Storage Configuration", "Select the target disk and filesystem. No disk is modified before confirmation."),
        "Regional" => ("Regional Configuration", "Choose language, timezone and keyboard layout."),
        "Administrator" => ("Administrator Configuration", "Create the initial openvcp administrator. Passwords are masked and never logged."),
        "Network" => ("Management Network Configuration", "Configure hostname, address, gateway, DNS and management interface."),
        "Deployment" => ("Deployment Configuration", "Choose standalone, create cluster or join an existing cluster."),
        "Cluster" => ("Cluster Configuration", "Configure the endpoint and enrollment credentials when required."),
        "Summary" => ("Installation Summary", "Verify every setting before the destructive installation begins."),
        "Installation" => ("Installation Progress", "Installing OpenVCP OS and validating the persistent system."),
        "Completed" => ("Installation Completed", "Remove the ISO and reboot into the installed OpenVCP OS."),
        _ => ("OpenVCP OS Installer", "Select an action to continue."),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let window = InstallerWindow::new()?;
    let step = Rc::new(RefCell::new(0usize));
    let next_step = step.clone();
    let weak = window.as_weak();
    window.on_next_clicked(move || {
        let mut current = next_step.borrow_mut();
        if *current < 11 { *current += 1; }
        if let Some(window) = weak.upgrade() {
            let name = STEPS[*current];
            let (title, description) = page_description(name);
            window.set_current_step(name.into());
            window.set_page_title(title.into());
            window.set_page_description(description.into());
            window.set_can_back(*current > 0 && *current < 11);
            window.set_installing(name == "Installation");
            window.set_completed(name == "Completed");
            window.set_form_hint(if name == "Summary" { "The selected disk will be erased only after pressing Install and confirming the operation." } else { "" }.into());
        }
    });
    let back_step = step.clone();
    let weak = window.as_weak();
    window.on_back_clicked(move || {
        let mut current = back_step.borrow_mut();
        if *current > 0 { *current -= 1; }
        if let Some(window) = weak.upgrade() {
            let name = STEPS[*current];
            let (title, description) = page_description(name);
            window.set_current_step(name.into());
            window.set_page_title(title.into());
            window.set_page_description(description.into());
            window.set_can_back(*current > 0);
        }
    });
    window.on_cancel_clicked(|| std::process::exit(0));
    window.on_help_clicked(|| {});
    window.on_back_clicked(|| {});
    window.on_next_clicked(|| {});
    window.run()?;
    Ok(())
}
