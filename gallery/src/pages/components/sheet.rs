//! Sheet examples for HeroUI v3.2.7.
use super::*;

impl Gallery {
    pub fn page_sheet(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let profession_query = self.demo_text("sheet-profession-search", "", cx);
        let profession_filter = profession_query.read(cx).value().to_lowercase();
        // Occupations from HeroUI v3.2.7's professions-picker example.
        let professions: Vec<h::ListBoxItem> = if self.demo_overlay("sheet-professions") {
            [
                "Accountants and Auditors",
                "Actors",
                "Actuaries",
                "Administrative Services Managers",
                "Advertising and Promotions Managers",
                "Advertising Sales Agents",
                "Aerospace Engineers",
                "Agricultural Engineers",
                "Air Traffic Controllers",
                "Aircraft Mechanics and Service Technicians",
                "Ambulance Drivers and Attendants",
                "Anesthesiologists",
                "Animal Control Workers",
                "Animators",
                "Arbitrators, Mediators, and Conciliators",
                "Architects, Except Landscape and Naval",
                "Architectural and Engineering Managers",
                "Archivists",
                "Art Directors",
                "Athletic Trainers",
                "Atmospheric and Space Scientists",
                "Audiologists",
                "Automotive Body and Related Repairers",
                "Automotive Service Technicians and Mechanics",
                "Baggage Porters and Bellhops",
                "Bakers",
                "Barbers",
                "Bartenders",
                "Bicycle Repairers",
                "Billing and Posting Clerks",
                "Biochemists and Biophysicists",
                "Biomedical Engineers",
                "Bookkeeping, Accounting, and Auditing Clerks",
                "Brickmasons and Blockmasons",
                "Broadcast Technicians",
                "Budget Analysts",
                "Bus Drivers",
                "Business Operations Specialists",
                "Butchers and Meat Cutters",
                "Cabinetmakers and Bench Carpenters",
                "Camera Operators, Television, Video, and Film",
                "Cardiovascular Technologists and Technicians",
                "Cargo and Freight Agents",
                "Carpenters",
                "Cashiers",
                "Cement Masons and Concrete Finishers",
                "Chefs and Head Cooks",
                "Chemical Engineers",
                "Chemists",
                "Chief Executives",
                "Child, Family, and School Social Workers",
                "Chiropractors",
                "Civil Engineers",
                "Claims Adjusters, Examiners, and Investigators",
                "Clinical Laboratory Technologists and Technicians",
                "Coaches and Scouts",
                "Commercial Pilots",
                "Community Health Workers",
                "Compensation and Benefits Managers",
                "Computer and Information Systems Managers",
                "Computer Hardware Engineers",
                "Computer Network Architects",
                "Computer Programmers",
                "Computer Systems Analysts",
                "Conservation Scientists",
                "Construction Laborers",
                "Construction Managers",
                "Correctional Officers and Jailers",
                "Cost Estimators",
                "Counselors",
                "Court Reporters and Simultaneous Captioners",
                "Credit Analysts",
                "Curators",
                "Customer Service Representatives",
                "Cybersecurity Analysts",
                "Data Scientists",
                "Database Administrators",
                "Dental Assistants",
                "Dental Hygienists",
                "Dentists",
                "Detectives and Criminal Investigators",
                "Diagnostic Medical Sonographers",
                "Dietitians and Nutritionists",
                "Directors, Religious Activities and Education",
                "Disc Jockeys",
                "Dispatchers",
                "Economists",
                "Editors",
                "Education Administrators",
                "Electrical Engineers",
                "Electricians",
                "Elementary School Teachers",
                "Emergency Management Directors",
                "Emergency Medical Technicians and Paramedics",
                "Environmental Engineers",
                "Environmental Scientists and Specialists",
                "Epidemiologists",
                "Event Planners",
                "Exercise Physiologists",
                "Fashion Designers",
                "Film and Video Editors",
                "Financial Analysts",
                "Financial Examiners",
                "Financial Managers",
                "Fire Inspectors and Investigators",
                "Firefighters",
                "Fitness Trainers and Aerobics Instructors",
                "Flight Attendants",
                "Floral Designers",
                "Food Scientists and Technologists",
                "Forensic Science Technicians",
                "Fundraisers",
                "Funeral Attendants",
                "General and Operations Managers",
                "Genetic Counselors",
                "Geographers",
                "Geoscientists",
                "Glaziers",
                "Graphic Designers",
                "Hairdressers, Hairstylists, and Cosmetologists",
                "Health and Safety Engineers",
                "Healthcare Social Workers",
                "Heating, Air Conditioning, and Refrigeration Mechanics",
                "High School Teachers",
                "Historians",
                "Home Health and Personal Care Aides",
                "Human Resources Managers",
                "Human Resources Specialists",
                "Hydrologists",
                "Industrial Designers",
                "Industrial Engineers",
                "Industrial Machinery Mechanics",
                "Information Security Analysts",
                "Insurance Appraisers",
                "Insurance Sales Agents",
                "Insurance Underwriters",
                "Interior Designers",
                "Interpreters and Translators",
                "Janitors and Cleaners",
                "Jewelers and Precious Stone Workers",
                "Journalists",
                "Judges and Magistrates",
                "Kindergarten Teachers",
                "Landscape Architects",
                "Lawyers",
                "Librarians and Media Collections Specialists",
                "Licensed Practical Nurses",
                "Loan Officers",
                "Locksmiths and Safe Repairers",
                "Logisticians",
                "Machine Learning Engineers",
                "Machinists",
                "Maids and Housekeeping Cleaners",
                "Management Analysts",
                "Marine Engineers and Naval Architects",
                "Market Research Analysts",
                "Marketing Managers",
                "Marriage and Family Therapists",
                "Massage Therapists",
                "Mathematicians",
                "Mechanical Engineers",
                "Medical Assistants",
                "Medical Records Specialists",
                "Medical Scientists",
                "Microbiologists",
                "Middle School Teachers",
                "Millwrights",
                "Mining and Geological Engineers",
                "Music Directors and Composers",
                "Musicians and Singers",
                "Network and Computer Systems Administrators",
                "Nuclear Engineers",
                "Nurse Anesthetists",
                "Nurse Practitioners",
                "Nursing Assistants",
                "Occupational Health and Safety Specialists",
                "Occupational Therapists",
                "Opticians, Dispensing",
                "Optometrists",
                "Orthodontists",
                "Paralegals and Legal Assistants",
                "Parking Enforcement Workers",
                "Pathologists",
                "Pediatricians",
                "Personal Financial Advisors",
                "Pest Control Workers",
                "Pharmacists",
                "Pharmacy Technicians",
                "Phlebotomists",
                "Photographers",
                "Physical Therapist Assistants",
                "Physical Therapists",
                "Physician Assistants",
                "Physicians and Surgeons",
                "Physicists",
                "Pipefitters and Steamfitters",
                "Plumbers",
                "Podiatrists",
                "Police Officers",
                "Political Scientists",
                "Postal Service Mail Carriers",
                "Postsecondary Teachers",
                "Preschool Teachers",
                "Private Detectives and Investigators",
                "Probation Officers",
                "Producers and Directors",
                "Product Managers",
                "Property Managers",
                "Prosthodontists",
                "Psychiatric Technicians",
                "Psychiatrists",
                "Psychologists",
                "Public Relations Managers",
                "Public Relations Specialists",
                "Purchasing Managers",
                "Radiation Therapists",
                "Radiologic Technologists and Technicians",
                "Real Estate Agents and Brokers",
                "Receptionists and Information Clerks",
                "Recreation Workers",
                "Recreational Therapists",
                "Registered Nurses",
                "Rehabilitation Counselors",
                "Reporters and Correspondents",
                "Respiratory Therapists",
                "Restaurant Cooks",
                "Roofers",
                "Sales Engineers",
                "Sales Managers",
                "School Bus Drivers",
                "School Psychologists",
                "Security Guards",
                "Sheet Metal Workers",
                "Sheriffs and Deputy Sheriffs",
                "Skincare Specialists",
                "Social and Community Service Managers",
                "Social Workers",
                "Software Developers",
                "Software Quality Assurance Analysts",
                "Sound Engineering Technicians",
                "Special Education Teachers",
                "Speech-Language Pathologists",
                "Statisticians",
                "Structural Iron and Steel Workers",
                "Substance Abuse Counselors",
                "Surgeons",
                "Survey Researchers",
                "Surveyors",
                "Tax Examiners and Collectors",
                "Tax Preparers",
                "Taxi Drivers and Chauffeurs",
                "Technical Writers",
                "Telecommunications Equipment Installers",
                "Tellers",
                "Training and Development Managers",
                "Training and Development Specialists",
                "Travel Agents",
                "Urban and Regional Planners",
                "UX Designers",
                "Veterinarians",
                "Veterinary Technologists and Technicians",
                "Waiters and Waitresses",
                "Water Treatment Plant Operators",
                "Web Developers",
                "Welders, Cutters, Solderers, and Brazers",
                "Writers and Authors",
                "Zoologists and Wildlife Biologists",
            ]
            .into_iter()
            .filter(|name| name.to_lowercase().contains(&profession_filter))
            .map(|name| h::ListBoxItem::new(name, name))
            .collect()
        } else {
            Vec::new()
        };
        let muted = cx.colors().muted;
        let copy = |text: &'static str| {
            gpui::div()
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(muted)
                .child(text)
        };
        let centered = |panel: gpui::Div| panel.max_w(px(420.)).right_0().mx(gpui::auto());
        let selected_profession = self.demo_text_value("sheet-profession");
        let controlled_open = self.demo_overlay("sheet-controlled");
        component_doc_page!(
            "Sheet",
            crate::pages::Page::Sheet.description(),
            crate::pages::Page::Sheet.import_line(),
            vec![
                // v3's Usage: secondary "Open Sheet" trigger, "Sheet
                // Title", the muted drag hint, and Cancel/Confirm footer
                // buttons that both close.
                (
                    "Usage",
                    col(vec![h::Sheet::new("sheet-basic")
                        .title("Sheet Title")
                        // v3 Basic: Content className "mx-auto max-h-[95vh] max-w-[420px]".
                        .sx(centered)
                        .default_open(self.demo_overlay("sheet-basic"))
                        .trigger(h::Button::new("sheet-basic-trigger")
                            .label("Open Sheet")
                            .variant(Variant::Secondary))
                        .close_trigger(
                            h::CloseButton::new("sheet-basic-close").aria_label("Dismiss details")
                        )
                        .child(gpui::div()
                            .text_size(px(14.))
                            .text_color(cx.colors().muted)
                            .child("This is a bottom sheet built with smooth drag-to-dismiss animations. Try dragging the handle down to close, or use the close button."))
                        .close_child(h::Button::new("sheet-basic-cancel")
                            .label("Cancel")
                            .variant(Variant::Secondary))
                        .close_child(h::Button::new("sheet-basic-confirm")
                            .label("Confirm")
                            .variant(Variant::Secondary))
                        .into_any_element()])
                ),
                (
                    "Placements",
                    gpui::div().flex().flex_wrap().max_w_full().gap(px(16.)).children([
                        (
                            "sheet-bottom",
                            "Bottom",
                            "sheet-bottom-close",
                            h::DrawerPlacement::Bottom
                        ),
                        (
                            "sheet-top",
                            "Top",
                            "sheet-top-close",
                            h::DrawerPlacement::Top
                        ),
                        (
                            "sheet-left",
                            "Left",
                            "sheet-left-close",
                            h::DrawerPlacement::Left
                        ),
                        (
                            "sheet-right",
                            "Right",
                            "sheet-right-close",
                            h::DrawerPlacement::Right
                        ),
                    ]
                    .into_iter()
                    .map(|(key, label, close, placement)| h::Sheet::new(key)
                        .title(format!("{label} Sheet"))
                        .placement(placement)
                        .backdrop(h::Backdrop::Blur)
                        .default_open(self.demo_overlay(key))
                        .trigger(h::Button::new(el_id(format!("{key}-open"))).label(label).variant(Variant::Secondary))
                        .close_trigger(h::CloseButton::new(close))
                        .child(gpui::div().text_size(px(14.)).line_height(px(20.)).text_color(cx.colors().muted)
                            .child(format!("This sheet slides in from the {} edge of the screen with a smooth spring-like animation.", label.to_lowercase())))
                        .close_child(h::Button::new(el_id(format!("{key}-cancel"))).label("Cancel").variant(Variant::Secondary))
                        .close_child(h::Button::new(el_id(format!("{key}-done"))).label("Done").variant(Variant::Secondary))
                    )).into_any_element()
                ),
                (
                    "Snap Points",
                    h::Sheet::new("sheet-snap")
                        .title("Snap Points")
                        .default_open(self.demo_overlay("sheet-snap"))
                        .trigger(h::Button::new("sheet-snap-trigger").label("Snap Points").variant(Variant::Secondary))
                        .snap_points([148., 355.])
                        .child(gpui::div().flex().flex_col().gap(px(16.)).child(copy("This sheet opens at 148px and snaps again at 355px. Dragging past the last detent reveals the full sheet, and the backdrop fades in after that point."))
                            .child(copy("Swipe up to reveal more content and fade the backdrop in."))
                            .children((2..=6).map(|level| gpui::div().text_size(px(14.)).line_height(px(20.))
                                .text_color(muted).child(format!("More content at this level ({level}).")))))
                        .into_any_element()
                ),
                (
                    "Snap Points (Sequential)",
                    h::Sheet::new("sheet-sequential")
                        .title("Snap points")
                        .default_open(self.demo_overlay("sheet-sequential"))
                        .trigger(h::Button::new("sheet-sequential-trigger").label("Sequential Snap Points").variant(Variant::Secondary))
                        .snap_points([148., 355.])
                        .child(copy("A swipe can move across several detents. Full height is the end of the gesture, so it is not listed as its own snap point."))
                        .into_any_element()
                ),
                (
                    "Snap Points (Custom Fade)",
                    h::Sheet::new("sheet-fade")
                        .title("Backdrop fade")
                        .default_open(self.demo_overlay("sheet-fade"))
                        .trigger(h::Button::new("sheet-fade-trigger").label("Custom Fade Index").variant(Variant::Secondary))
                        .snap_points([150., 300., 450.])
                        .child(copy("The backdrop stays clear through the snap points and fades in only after the last detent, as the sheet opens to its full height."))
                        .into_any_element()
                ),
                (
                    "Backdrop Variants",
                    overlay_row([
                        (
                            "sheet-opaque",
                            "sheet-opaque-open",
                            "sheet-opaque-close",
                            h::Backdrop::Opaque
                        ),
                        (
                            "sheet-blur",
                            "sheet-blur-open",
                            "sheet-blur-close",
                            h::Backdrop::Blur
                        ),
                        (
                            "sheet-transparent",
                            "sheet-transparent-open",
                            "sheet-transparent-close",
                            h::Backdrop::Transparent
                        ),
                    ]
                    .into_iter()
                    .map(|(key, trigger, close, backdrop)| h::Sheet::new(key)
                        .title(format!("Backdrop: {}", backdrop.label()))
                        .backdrop(backdrop)
                        .default_open(self.demo_overlay(key))
                        .trigger(h::Button::new(trigger).label(backdrop.label()).variant(Variant::Secondary))
                        .close_trigger(h::CloseButton::new(close))
                        .child(h::a11y::static_text(el_id(format!("{key}-copy")),
                            format!("This sheet uses the {} backdrop variant.", backdrop.label().to_ascii_lowercase()), cx)
                            .text_size(px(14.)).text_color(cx.colors().muted).whitespace_normal())
                        .close_child(h::Button::new(el_id(format!("{key}-done"))).label("Close").full_width(true))
                        .into_any_element()))
                ),
                (
                    "Non-Dismissable",
                    h::Sheet::new("sheet-non-dismissable")
                        .title("Confirm Action")
                        .default_open(self.demo_overlay("sheet-non-dismissable"))
                        .trigger(h::Button::new("sheet-non-dismissable-trigger").label("Important Action").variant(Variant::Secondary))
                        .is_dismissible(false)
                        .sx(centered)
                        .child(copy("This sheet cannot be dismissed by clicking outside or dragging. You must use one of the buttons below."))
                        .close_child(h::Button::new("sheet-non-dismissable-cancel").label("Cancel").variant(Variant::Secondary))
                        .close_child(h::Button::new("sheet-non-dismissable-done").label("Confirm").variant(Variant::Secondary))
                        .into_any_element()
                ),
                (
                    "Scrollable Content",
                    h::Sheet::new("sheet-scroll")
                        .title("Terms & Conditions")
                        .default_open(self.demo_overlay("sheet-scroll"))
                        .trigger(h::Button::new("sheet-scroll-trigger").label("Terms & Conditions").variant(Variant::Secondary))
                        .close_trigger(h::CloseButton::new("sheet-scroll-close"))
                        .sx(centered)
                        .child(gpui::div().flex().flex_col().gap(px(12.)).children((1..=20).map(|index|
                            gpui::div().flex_shrink_0().text_size(px(14.)).line_height(px(20.)).text_color(muted)
                                .child(format!("Paragraph {index}: Lorem ipsum dolor sit amet, consectetur adipiscing elit. Nullam pulvinar risus non risus hendrerit venenatis. Pellentesque sit amet hendrerit risus, sed porttitor quam. Donec nec vestibulum libero.")))))
                        .close_child(h::Button::new("sheet-scroll-cancel").label("Decline").variant(Variant::Secondary))
                        .close_child(h::Button::new("sheet-scroll-done").label("Accept").variant(Variant::Secondary))
                        .into_any_element()
                ),
                (
                    "With Form",
                    h::Sheet::new("sheet-form")
                        .title("Edit Profile")
                        .default_open(self.demo_overlay("sheet-form"))
                        .trigger(h::Button::new("sheet-form-trigger").label("Edit Profile").variant(Variant::Secondary))
                        .close_trigger(h::CloseButton::new("sheet-form-close"))
                        .placement(h::DrawerPlacement::Right)
                        .sx(|panel| panel.w(px(400.)).max_w_full())
                        .child(gpui::div().flex().flex_col().gap(px(16.))
                            .child(h::TextField::new(self.demo_text("sheet-name", "", cx))
                                .name("name").label("Name").placeholder("Enter your name")
                                .variant(FieldVariant::Secondary).full_width())
                            .child(h::TextField::new(self.demo_text("sheet-email", "", cx))
                                .name("email").label("Email").placeholder("Enter your email")
                                .input_type(h::InputType::Email).variant(FieldVariant::Secondary).full_width())
                            .child(h::TextField::new(self.demo_text("sheet-bio", "", cx))
                                .name("bio").label("Bio").placeholder("Tell us about yourself")
                                .variant(FieldVariant::Secondary).full_width()))
                        .close_child(h::Button::new("sheet-form-cancel").label("Cancel").variant(Variant::Secondary))
                        .close_child(h::Button::new("sheet-form-done").label("Save Changes").variant(Variant::Secondary))
                        .into_any_element()
                ),
                (
                    "Detached",
                    overlay_row([
                        ("sheet-detached", "Bottom", h::DrawerPlacement::Bottom),
                        ("sheet-detached-top", "Top", h::DrawerPlacement::Top),
                        ("sheet-detached-left", "Left", h::DrawerPlacement::Left),
                        ("sheet-detached-right", "Right", h::DrawerPlacement::Right),
                    ].into_iter().map(|(key, label, placement)| {
                        h::Sheet::new(key)
                            .title(format!("Detached {}", label.to_lowercase()))
                            .placement(placement).is_detached(true)
                            .default_open(self.demo_overlay(key))
                            .trigger(h::Button::new(el_id(format!("{key}-trigger"))).label(label).variant(Variant::Secondary))
                            .sx(|panel| match placement {
                                h::DrawerPlacement::Bottom | h::DrawerPlacement::Top =>
                                    panel.max_w(px(420.)).right(px(8.)).mx(gpui::auto()),
                                _ => panel.max_w(px(310.)),
                            })
                            .child(copy("The sheet floats away from the viewport edge with rounded corners on all sides."))
                            .into_any_element()
                    }))
                ),
                (
                    "Controlled State",
                    gpui::div().flex().items_center().gap(px(12.))
                        .child(h::Sheet::new("sheet-controlled")
                            .title("Controlled Sheet")
                            .trigger(h::Button::new("sheet-controlled-trigger").label("Open Sheet")
                                .size(Size::Sm).variant(Variant::Secondary))
                            .close_trigger(h::CloseButton::new("sheet-controlled-close"))
                            .child(h::a11y::static_text("sheet-control-body",
                                "This sheet is controlled via isOpen and onOpenChange props. The parent manages the state externally.", cx)
                                .text_size(px(14.)).line_height(px(20.)).text_color(cx.colors().muted).whitespace_normal())
                            .close_child(h::Button::new("sheet-controlled-done").label("Close"))
                            .is_open(controlled_open)
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.set_demo_flag("sheet-controlled", *open);
                                cx.notify();
                            })))
                        .child(h::Button::new("sheet-controlled-toggle").label("Toggle")
                            .size(Size::Sm).variant(Variant::Secondary)
                            .on_press(cx.listener(move |this, _, _, cx| {
                                this.set_demo_flag("sheet-controlled", !controlled_open);
                                cx.notify();
                            })))
                        .child(overlay_status("sheet-controlled", controlled_open, cx))
                        .into_any_element()
                ),
                (
                    "Handle Only",
                    h::Sheet::new("sheet-handle")
                        .title("Swipe the sheet")
                        .default_open(self.demo_overlay("sheet-handle"))
                        .trigger(h::Button::new("sheet-handle-trigger").label("Handle Only").variant(Variant::Secondary))
                        .close_trigger(h::CloseButton::new("sheet-handle-close"))
                        .sx(centered)
                        .child(copy("The handle is a visual grip. Swipe anywhere on the sheet until it is fully expanded. After that, the body scrolls instead of moving the sheet."))
                        .close_child(h::Button::new("sheet-handle-done").label("Done").variant(Variant::Secondary))
                        .into_any_element()
                ),
                (
                    "Nested Sheets",
                    h::Sheet::new("sheet-nested")
                        .title("Parent Sheet")
                        .default_open(self.demo_overlay("sheet-nested"))
                        .trigger(h::Button::new("sheet-nested-trigger").label("Open Parent Sheet").variant(Variant::Secondary))
                        .close_trigger(h::CloseButton::new("sheet-nested-close"))
                        .sx(|panel| centered(panel).h(px(320.)))
                        .child(copy("This is the parent sheet. Open a nested sheet from here — the parent will scale down and the child slides on top.").mb(px(16.)))
                        .nested_child(h::Sheet::new("sheet-nested-child")
                            .title("Nested Sheet")
                            .sx(|panel| centered(panel).h(px(320.)))
                            .trigger(h::Button::new("sheet-child-trigger").label("Open Nested Sheet")
                                .variant(Variant::Secondary).full_width(true))
                            .close_trigger(h::CloseButton::new("sheet-child-close"))
                            .child(copy("This is a nested sheet that sits on top of the parent. Drag it down to dismiss and return to the parent sheet.").mb(px(16.)))
                            .close_child(h::Button::new("sheet-child-back").label("Back").variant(Variant::Secondary))
                            .nested_child(h::Sheet::new("sheet-grandchild")
                                .title("Third Level")
                                .sx(|panel| centered(panel).h(px(320.)))
                                .trigger(h::Button::new("sheet-deeper").label("Go Deeper")
                                    .variant(Variant::Secondary).full_width(true))
                                .close_trigger(h::CloseButton::new("sheet-grandchild-close"))
                                .child(copy("Three levels deep! Each parent sheet scales down as the next one opens, creating a stacking effect."))
                                .close_child(h::Button::new("sheet-grandchild-done").label("Close").full_width(true))))
                        .into_any_element()
                ),
                (
                    "Professions Picker",
                    gpui::div().flex().flex_col().items_center().gap(px(12.))
                        .child(h::Sheet::new("sheet-professions")
                            .aria_label("Choose Occupation")
                            .trigger(h::Button::new("sheet-professions-trigger")
                                .label("Choose Occupation").variant(Variant::Secondary))
                            .is_open(self.demo_overlay("sheet-professions"))
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.set_demo_flag("sheet-professions", *open);
                                if !open {
                                    this.demo_text["sheet-profession-search"].update(cx, |field, cx| {
                                        field.set_value("");
                                        cx.notify();
                                    });
                                }
                                cx.notify();
                            }))
                            .sx(centered)
                            .snap_points([355.])
                            .child(h::SearchField::new(profession_query)
                                .aria_label("Search occupations")
                                .placeholder("Search").variant(FieldVariant::Secondary).full_width()
                                .on_change(cx.listener(|_, _: &str, _, cx| cx.notify())))
                            .child(if professions.is_empty() {
                                // v3's EmptyState: magnifier over the muted
                                // copy, 8px apart, filling the sheet body.
                                gpui::div().min_h(px(128.)).flex().flex_col().items_center().justify_center().gap(px(8.))
                                    .child(gpui::svg().path(h::icons::SEARCH).size(px(20.)).text_color(muted))
                                    .child(copy("No occupations found.")).into_any_element()
                            } else {
                                h::ListBox::new("sheet-profession-list", professions)
                                    .aria_label("Occupations")
                                    .row_height(px(36.))
                                    .selection_mode(SelectionMode::Single)
                                    .on_action(cx.listener(|this, key: &SharedString, _, cx| {
                                        this.set_demo_text_value("sheet-profession", key.to_string());
                                        this.set_demo_flag("sheet-professions", false);
                                        this.demo_text["sheet-profession-search"].update(cx, |field, cx| {
                                            field.set_value("");
                                            cx.notify();
                                        });
                                        cx.notify();
                                    })).into_any_element()
                            }))
                        .child(gpui::div().flex().gap(px(4.)).text_size(px(14.)).line_height(px(20.))
                            .text_color(muted).child("Selected:")
                            .when(!selected_profession.is_empty(), |row| row.child(gpui::div()
                                .font_weight(gpui::FontWeight::MEDIUM).text_color(cx.colors().foreground)
                                .child(selected_profession))))
                        .into_any_element()
                ),
            ],
            cx
        )
    }
}
