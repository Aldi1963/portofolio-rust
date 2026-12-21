use rusqlite::types::Value;
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::sync::Mutex;

pub struct Db(pub Mutex<Connection>);

pub type Row = HashMap<String, Value>;

pub fn v_str(row: &Row, key: &str) -> String {
    match row.get(key) {
        Some(Value::Text(s)) => s.clone(),
        Some(Value::Integer(i)) => i.to_string(),
        Some(Value::Real(f)) => {
            if f.fract() == 0.0 {
                format!("{}", *f as i64)
            } else {
                format!("{}", f)
            }
        }
        _ => String::new(),
    }
}

pub fn v_i64(row: &Row, key: &str) -> i64 {
    match row.get(key) {
        Some(Value::Integer(i)) => *i,
        Some(Value::Real(f)) => *f as i64,
        Some(Value::Text(s)) => s.parse().unwrap_or(0),
        _ => 0,
    }
}

pub fn v_f64(row: &Row, key: &str) -> f64 {
    match row.get(key) {
        Some(Value::Real(f)) => *f,
        Some(Value::Integer(i)) => *i as f64,
        Some(Value::Text(s)) => s.parse().unwrap_or(0.0),
        _ => 0.0,
    }
}

pub fn query_rows(conn: &Connection, sql: &str, args: &[&dyn rusqlite::ToSql]) -> Vec<Row> {
    let mut stmt = match conn.prepare(sql) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("SQL prepare error: {} :: {}", e, sql);
            return Vec::new();
        }
    };
    let cols: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    let rows = stmt.query_map(args, |r| {
        let mut map = Row::new();
        for (i, c) in cols.iter().enumerate() {
            let v: Value = r.get(i).unwrap_or(Value::Null);
            map.insert(c.clone(), v);
        }
        Ok(map)
    });
    match rows {
        Ok(iter) => iter.filter_map(|r| r.ok()).collect(),
        Err(e) => {
            eprintln!("SQL query error: {} :: {}", e, sql);
            Vec::new()
        }
    }
}

pub fn query_one(conn: &Connection, sql: &str, args: &[&dyn rusqlite::ToSql]) -> Option<Row> {
    query_rows(conn, sql, args).into_iter().next()
}

pub fn count(conn: &Connection, sql: &str, args: &[&dyn rusqlite::ToSql]) -> i64 {
    conn.query_row(sql, args, |r| r.get::<_, i64>(0))
        .unwrap_or(0)
}

pub fn get_settings(conn: &Connection) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for row in query_rows(conn, "SELECT setting_key, setting_value FROM settings", &[]) {
        map.insert(v_str(&row, "setting_key"), v_str(&row, "setting_value"));
    }
    map
}

pub fn setting<'a>(settings: &'a HashMap<String, String>, key: &str, default: &'a str) -> &'a str {
    settings
        .get(key)
        .map(|s| s.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(default)
}

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT NOT NULL UNIQUE,
    email TEXT NOT NULL DEFAULT '',
    password TEXT NOT NULL,
    full_name TEXT NOT NULL DEFAULT '',
    role TEXT NOT NULL DEFAULT 'admin',
    login_attempts INTEGER NOT NULL DEFAULT 0,
    locked_until TEXT,
    last_login TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS sessions (
    token TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    csrf TEXT NOT NULL,
    expires_at INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS categories (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    type TEXT NOT NULL DEFAULT 'project',
    description TEXT,
    color TEXT DEFAULT '#2563eb',
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS projects (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    short_description TEXT,
    description TEXT NOT NULL DEFAULT '',
    thumbnail TEXT,
    demo_url TEXT,
    github_url TEXT,
    technologies TEXT,
    client_name TEXT,
    project_date TEXT,
    role TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT '',
    problem TEXT NOT NULL DEFAULT '',
    solution TEXT NOT NULL DEFAULT '',
    features TEXT NOT NULL DEFAULT '',
    results TEXT NOT NULL DEFAULT '',
    gallery TEXT NOT NULL DEFAULT '',
    is_featured INTEGER NOT NULL DEFAULT 0,
    is_active INTEGER NOT NULL DEFAULT 1,
    sort_order INTEGER NOT NULL DEFAULT 0,
    views INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS blogs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    excerpt TEXT,
    content TEXT NOT NULL DEFAULT '',
    thumbnail TEXT,
    tags TEXT,
    status TEXT NOT NULL DEFAULT 'draft',
    is_featured INTEGER NOT NULL DEFAULT 0,
    views INTEGER NOT NULL DEFAULT 0,
    published_at TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS comments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    blog_id INTEGER NOT NULL REFERENCES blogs(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    email TEXT NOT NULL,
    content TEXT NOT NULL,
    is_approved INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS services (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    description TEXT NOT NULL DEFAULT '',
    icon TEXT DEFAULT 'code',
    price REAL,
    price_unit TEXT DEFAULT 'project',
    features TEXT,
    is_popular INTEGER NOT NULL DEFAULT 0,
    is_active INTEGER NOT NULL DEFAULT 1,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS testimonials (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    client_name TEXT NOT NULL,
    client_position TEXT,
    client_company TEXT,
    client_avatar TEXT,
    content TEXT NOT NULL,
    rating INTEGER NOT NULL DEFAULT 5,
    is_active INTEGER NOT NULL DEFAULT 1,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS contacts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    email TEXT NOT NULL,
    phone TEXT,
    subject TEXT NOT NULL,
    message TEXT NOT NULL,
    is_read INTEGER NOT NULL DEFAULT 0,
    is_replied INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS settings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    setting_key TEXT NOT NULL UNIQUE,
    setting_value TEXT,
    setting_group TEXT NOT NULL DEFAULT 'general',
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS visitors (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ip_address TEXT,
    user_agent TEXT,
    page_visited TEXT,
    visited_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS newsletter (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    email TEXT NOT NULL UNIQUE,
    is_active INTEGER NOT NULL DEFAULT 1,
    subscribed_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS skills (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    percentage INTEGER NOT NULL DEFAULT 80,
    category TEXT NOT NULL DEFAULT 'technical',
    color TEXT DEFAULT '#2563eb',
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS experience (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    company TEXT,
    location TEXT,
    description TEXT,
    type TEXT NOT NULL DEFAULT 'work',
    start_date TEXT,
    end_date TEXT,
    is_current INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL DEFAULT 0,
    highlights TEXT NOT NULL DEFAULT '',
    technologies TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS faqs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    question TEXT NOT NULL,
    answer TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

pub fn open(path: &str) -> Db {
    let conn = Connection::open(path).expect("gagal membuka database SQLite");
    conn.execute_batch(
        "PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; PRAGMA synchronous=NORMAL;",
    )
    .ok();
    conn.execute_batch(SCHEMA).expect("gagal membuat skema");
    migrate(&conn);
    seed(&conn);
    Db(Mutex::new(conn))
}

/// Migrasi aditif: tambah kolom studi kasus proyek bila belum ada.
/// Kolom baru selalu berdefault kosong agar data lama tetap tampil rapi.
fn migrate(conn: &Connection) {
    let existing: Vec<String> = query_rows(conn, "PRAGMA table_info(projects)", &[])
        .iter()
        .map(|r| v_str(r, "name"))
        .collect();
    for col in ["role", "status", "problem", "solution", "features", "results", "gallery"] {
        if !existing.iter().any(|c| c == col) {
            conn.execute(
                &format!("ALTER TABLE projects ADD COLUMN {} TEXT NOT NULL DEFAULT ''", col),
                [],
            )
            .ok();
        }
    }
    let exp_cols: Vec<String> = query_rows(conn, "PRAGMA table_info(experience)", &[])
        .iter()
        .map(|r| v_str(r, "name"))
        .collect();
    for col in ["highlights", "technologies"] {
        if !exp_cols.iter().any(|c| c == col) {
            conn.execute(
                &format!("ALTER TABLE experience ADD COLUMN {} TEXT NOT NULL DEFAULT ''", col),
                [],
            )
            .ok();
        }
    }
}

fn seed(conn: &Connection) {
    let has_settings = count(conn, "SELECT COUNT(*) FROM settings", &[]);
    if has_settings > 0 {
        return;
    }
    println!("Database kosong — mengisi data awal (seed)…");

    // Admin pertama dari environment
    let username = std::env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_string());
    let password = std::env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "admin123".to_string());
    let hash = crate::auth::hash_password(&password);
    conn.execute(
        "INSERT INTO users (username, email, password, full_name, role) VALUES (?1, ?2, ?3, ?4, 'admin')",
        params![username, "admin@portfolio.com", hash, "Aldi Developer"],
    )
    .ok();
    if std::env::var("ADMIN_PASSWORD").is_err() {
        println!(
            "PERINGATAN: admin dibuat dengan password default. Login sebagai '{}' lalu segera ganti password, atau set env ADMIN_PASSWORD sebelum jalan pertama.",
            username
        );
    }

    conn.execute_batch(SEED_SQL).expect("gagal seed data awal");
    conn.execute_batch(SEED_BLOG_SQL).expect("gagal seed blog");
}

const SEED_BLOG_SQL: &str = r#"
INSERT OR IGNORE INTO blogs (category_id, title, slug, excerpt, content, tags, status, is_featured, published_at) VALUES
(5, 'Building Modern Web Applications with PHP 8', 'building-modern-web-applications-php-8', 'Discover the latest features in PHP 8 and how to leverage them for building scalable, modern web applications.', '<h2>Introduction</h2><p>PHP 8 brings significant improvements to the language, making it more powerful and expressive than ever. In this article, we will explore the key features and best practices for building modern web applications.</p><h2>Key Features</h2><p>PHP 8 introduces named arguments, union types, attributes, match expressions, and the JIT compiler. These features allow developers to write cleaner, more maintainable code.</p><h2>Best Practices</h2><p>When building modern PHP applications, consider using:</p><ul><li>Strict typing for better code quality</li><li>PSR standards for consistency</li><li>Composer for dependency management</li><li>PDO for database operations</li><li>Environment variables for configuration</li></ul><h2>Conclusion</h2><p>PHP 8 is a modern, powerful language suitable for building enterprise-grade web applications. Embrace the new features and follow best practices for optimal results.</p>', 'PHP,Web Development,Backend,Programming', 'published', 1, datetime('now', '-6 days')),
(6, 'Getting Started with Tailwind CSS', 'getting-started-tailwind-css', 'A comprehensive guide to using Tailwind CSS for rapid UI development with utility-first approach.', '<h2>What is Tailwind CSS?</h2><p>Tailwind CSS is a utility-first CSS framework that provides low-level utility classes to build custom designs without writing custom CSS. It is highly customizable and efficient.</p><h2>Installation</h2><p>You can install Tailwind via npm or use the CDN for quick prototyping. The framework works great with any build tool and frontend framework.</p><h2>Core Concepts</h2><p>The utility-first approach means you apply pre-existing classes directly in your HTML. This leads to faster development, consistent design, and smaller CSS bundles in production.</p><h2>Responsive Design</h2><p>Tailwind makes responsive design intuitive with mobile-first breakpoint prefixes like sm:, md:, lg:, and xl:.</p>', 'CSS,Frontend,Design,Tailwind', 'published', 0, datetime('now', '-3 days')),
(7, '10 VS Code Extensions Every Developer Needs', '10-vscode-extensions-every-developer-needs', 'Boost your productivity with these essential VS Code extensions for web development.', '<h2>Essential Extensions</h2><p>Visual Studio Code is the most popular code editor, and its extension ecosystem makes it incredibly powerful. Here are 10 must-have extensions for every web developer.</p><h2>1. Prettier</h2><p>Automatic code formatting that keeps your codebase consistent.</p><h2>2. ESLint</h2><p>JavaScript linting to catch errors and enforce coding standards.</p><h2>3. GitLens</h2><p>Supercharge your Git capabilities within VS Code.</p><h2>4. Auto Rename Tag</h2><p>Automatically rename paired HTML/XML tags.</p><h2>5. Bracket Pair Colorizer</h2><p>Color-code matching brackets for better readability.</p>', 'Tools,VS Code,Productivity,Development', 'published', 0, datetime('now', '-1 days'));
"#;

const SEED_SQL: &str = r#"
INSERT OR IGNORE INTO categories (name, slug, type, description, color, sort_order) VALUES
('Web Development', 'web-development', 'project', 'Website and web application projects', '#2563eb', 1),
('Mobile App', 'mobile-app', 'project', 'Mobile application projects', '#00cc88', 2),
('UI/UX Design', 'ui-ux-design', 'project', 'User interface and experience design', '#ff6600', 3),
('Branding', 'branding', 'project', 'Brand identity and logo design', '#cc00ff', 4),
('Technology', 'technology', 'blog', 'Tech articles and tutorials', '#0ea5e9', 1),
('Tutorial', 'tutorial', 'blog', 'Step by step guides', '#00cc88', 2),
('Tips & Tricks', 'tips-tricks', 'blog', 'Quick tips for developers', '#ff6600', 3);

INSERT OR IGNORE INTO settings (setting_key, setting_value, setting_group) VALUES
('site_name', 'Aldi Portfolio', 'general'),
('site_url', 'https://aldi.clidi.net', 'general'),
('site_tagline', 'Full Stack Developer & Designer', 'general'),
('site_description', 'Professional portfolio website showcasing my projects, skills, and services as a full stack developer.', 'general'),
('owner_name', 'Aldi', 'profile'),
('owner_title', 'Full Stack Developer', 'profile'),
('owner_email', 'hello@aldidev.com', 'profile'),
('owner_phone', '+62 812 3456 7890', 'profile'),
('owner_address', 'Jakarta, Indonesia', 'profile'),
('owner_bio', 'Passionate full stack developer with 5+ years of experience building modern web applications. Specialized in PHP, JavaScript, and cloud technologies.', 'profile'),
('owner_avatar', '', 'profile'),
('social_github', 'https://github.com/Aldi1963', 'social'),
('social_linkedin', 'https://linkedin.com/in/aldi', 'social'),
('social_twitter', 'https://twitter.com/aldi', 'social'),
('social_instagram', 'https://instagram.com/aldi', 'social'),
('hero_title', 'Hi, I am Aldi', 'home'),
('hero_subtitle', 'Full Stack Developer | UI/UX Designer | Freelancer', 'home'),
('hero_description', 'I craft beautiful, functional, and scalable digital experiences that make an impact.', 'home'),
('hero_typing_texts', 'Web Developer,UI/UX Designer,Freelancer,Problem Solver', 'home'),
('stats_projects', '50', 'home'),
('stats_clients', '30', 'home'),
('stats_experience', '5', 'home'),
('stats_awards', '12', 'home'),
('footer_text', '© Aldi Portfolio. All rights reserved.', 'general'),
('whatsapp_number', '6281234567890', 'integration'),
('whatsapp_message', 'Hello! I want to discuss a project with you.', 'integration'),
('maintenance_mode', '0', 'security');

INSERT OR IGNORE INTO skills (name, percentage, category, color, sort_order) VALUES
('PHP', 90, 'backend', '#777BB4', 1),
('JavaScript', 85, 'frontend', '#F7DF1E', 2),
('MySQL', 88, 'backend', '#4479A1', 3),
('HTML/CSS', 95, 'frontend', '#E34F26', 4),
('React', 75, 'frontend', '#61DAFB', 5),
('Node.js', 70, 'backend', '#339933', 6),
('Laravel', 85, 'backend', '#FF2D20', 7),
('Python', 65, 'backend', '#3776AB', 8),
('Git', 88, 'tools', '#F05032', 9),
('Docker', 60, 'tools', '#2496ED', 10),
('Figma', 80, 'design', '#F24E1E', 11),
('Tailwind CSS', 85, 'frontend', '#06B6D4', 12);

INSERT OR IGNORE INTO experience (title, company, location, description, type, start_date, end_date, is_current, sort_order) VALUES
('Senior Full Stack Developer', 'Tech Startup Inc.', 'Jakarta, Indonesia', 'Leading development team, building scalable web applications using modern technologies. Managing CI/CD pipelines and cloud infrastructure.', 'work', '2022-01-01', NULL, 1, 1),
('Full Stack Developer', 'Digital Agency Co.', 'Bandung, Indonesia', 'Developed 20+ client websites and web applications. Specialized in PHP, Laravel, and JavaScript frameworks.', 'work', '2020-03-01', '2021-12-31', 0, 2),
('Junior Web Developer', 'Freelance', 'Remote', 'Started freelancing career building WordPress sites and custom PHP applications for small businesses.', 'work', '2019-01-01', '2020-02-28', 0, 3),
('Bachelor of Computer Science', 'Universitas Indonesia', 'Jakarta, Indonesia', 'Graduated with honors. Focused on software engineering and database systems.', 'education', '2015-09-01', '2019-07-01', 0, 4),
('AWS Certified Developer', 'Amazon Web Services', 'Online', 'Associate level certification for cloud development.', 'certification', '2023-06-01', '2026-06-01', 0, 5);

INSERT OR IGNORE INTO services (title, slug, description, icon, price, price_unit, features, is_popular, sort_order) VALUES
('Web Development', 'web-development', 'Custom website development with modern technologies, responsive design, and optimized performance.', 'code', 5000000, 'project', 'Responsive Design,SEO Optimized,Fast Loading,CMS Integration,1 Month Support', 0, 1),
('Full Stack Application', 'full-stack-application', 'Complete web application development from frontend to backend with database design and API development.', 'layers', 15000000, 'project', 'Custom Architecture,API Development,Database Design,Admin Panel,3 Months Support,Source Code', 1, 2),
('UI/UX Design', 'ui-ux-design', 'Modern and intuitive user interface design with user experience research and prototyping.', 'palette', 3000000, 'project', 'Wireframing,Prototyping,User Research,Design System,Figma Source File', 0, 3),
('Maintenance & Support', 'maintenance-support', 'Ongoing website maintenance, updates, bug fixes, and performance optimization.', 'wrench', 2000000, 'month', 'Bug Fixes,Security Updates,Performance Monitoring,Weekly Backups,Priority Support', 0, 4);

INSERT OR IGNORE INTO testimonials (client_name, client_position, client_company, content, rating, sort_order) VALUES
('Budi Santoso', 'CEO', 'TechVenture ID', 'Exceptional developer! Delivered our e-commerce platform ahead of schedule with outstanding quality. The code is clean, well-documented, and the performance is incredible.', 5, 1),
('Sarah Williams', 'Product Manager', 'Digital Solutions Co.', 'Working with Aldi was a fantastic experience. He understood our requirements perfectly and delivered a beautiful, functional application that exceeded our expectations.', 5, 2),
('Ahmad Rizky', 'Founder', 'StartupHub', 'Professional, responsive, and incredibly skilled. Aldi transformed our idea into a fully functional SaaS platform. Highly recommended for any web development project.', 5, 3),
('Lisa Chen', 'Marketing Director', 'GlobalBrand Asia', 'The portfolio website Aldi created for us perfectly captures our brand identity. Fast, beautiful, and SEO-optimized. Our organic traffic increased by 200%!', 4, 4);

INSERT OR IGNORE INTO projects (category_id, title, slug, short_description, description, technologies, client_name, project_date, is_featured, sort_order, demo_url, github_url) VALUES
(1, 'E-Commerce Platform', 'e-commerce-platform', 'A full-featured e-commerce platform with payment integration and inventory management.', 'Built a complete e-commerce solution featuring product management, shopping cart, secure checkout with multiple payment gateways, order tracking, and admin dashboard. Implemented real-time inventory management and automated email notifications.', 'PHP,Laravel,MySQL,Vue.js,Stripe,Redis', 'TechVenture ID', '2024-01-15', 1, 1, 'https://demo.example.com', 'https://github.com/Aldi1963'),
(1, 'Project Management App', 'project-management-app', 'A collaborative project management tool with real-time updates and team communication.', 'Developed a project management application with features including task boards, time tracking, file sharing, team chat, and automated reporting. Supports real-time collaboration using WebSockets.', 'React,Node.js,MongoDB,Socket.io,AWS', 'Digital Solutions Co.', '2023-11-20', 1, 2, 'https://demo.example.com', 'https://github.com/Aldi1963'),
(3, 'Finance Dashboard UI', 'finance-dashboard-ui', 'A modern financial dashboard with data visualization and analytics.', 'Designed and developed an intuitive financial dashboard with interactive charts, real-time data visualization, portfolio tracking, and customizable widgets. Dark mode supported with smooth animations.', 'Figma,React,D3.js,Tailwind CSS', 'GlobalBrand Asia', '2023-08-10', 1, 3, 'https://demo.example.com', ''),
(2, 'Health & Fitness App', 'health-fitness-app', 'A cross-platform mobile application for health tracking and workout planning.', 'Created a comprehensive health and fitness mobile app with workout planning, calorie tracking, progress photos, social features, and AI-powered recommendations. Available on iOS and Android.', 'React Native,Firebase,Node.js,TensorFlow Lite', 'StartupHub', '2023-05-01', 0, 4, 'https://demo.example.com', 'https://github.com/Aldi1963'),
(4, 'Brand Identity - TechFlow', 'brand-identity-techflow', 'Complete brand identity package for a tech startup.', 'Developed a comprehensive brand identity including logo design, color palette, typography system, business cards, social media templates, and brand guidelines document. Modern, clean, and versatile design that works across all media.', 'Illustrator,Photoshop,Figma,After Effects', 'TechFlow Startup', '2023-03-15', 0, 5, '', ''),
(1, 'Real Estate Platform', 'real-estate-platform', 'A property listing platform with advanced search and virtual tours.', 'Built a real estate platform with property listings, advanced filtering, map integration, virtual 3D tours, mortgage calculator, and agent management. Responsive design optimized for all devices.', 'PHP,MySQL,JavaScript,Google Maps API,Three.js', 'PropertyHub ID', '2024-03-01', 1, 6, 'https://demo.example.com', 'https://github.com/Aldi1963');

INSERT OR IGNORE INTO faqs (question, answer, sort_order) VALUES
('What technologies do you work with?', 'I specialize in PHP, JavaScript, MySQL, Laravel, React, Vue.js, Node.js, and modern CSS frameworks like Tailwind CSS. I also have experience with cloud services (AWS, GCP) and DevOps tools.', 1),
('How long does a typical project take?', 'Project timelines vary depending on complexity. A simple website takes 1-2 weeks, while a full web application can take 1-3 months. I provide detailed timelines during the proposal phase.', 2),
('Do you offer maintenance after project completion?', 'Yes! I offer ongoing maintenance packages that include bug fixes, security updates, performance monitoring, and feature additions. Support starts from the day of project delivery.', 3),
('What is your payment structure?', 'I typically work with a 50% upfront deposit and 50% upon completion. For larger projects, we can arrange milestone-based payments. I accept bank transfer and various digital payment methods.', 4),
('Can you work with existing codebases?', 'Absolutely! I frequently work with existing projects for bug fixes, feature additions, performance optimization, and code refactoring. I will first review the codebase and provide recommendations.', 5),
('Do you sign NDAs?', 'Yes, I am happy to sign Non-Disclosure Agreements. Client confidentiality and data security are top priorities in all my projects.', 6);
"#;
