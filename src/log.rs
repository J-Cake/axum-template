use axum::extract::Request;
use axum::response::IntoResponse;
use chrono::Local;
use crate::log::colours::ColouredStringBuilder;

pub(crate) fn now() -> String {
	Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub mod colours {
	use std::fmt::Debug;
	use std::fmt::FormattingOptions;
	use std::ops::Deref;
	use std::ops::DerefMut;
	use crate::log::now;

	const RESET: &str = "\x1b[m";

	macro_rules! colours {
	($(const $name:ident = $colour:literal;)*) => {
		#[allow(unused_variables)]
		$(
			pub fn $name(mut self, text: impl AsRef<str>) -> Self {
				if self.use_colours {
					self.str.push_str($colour);
					self.str.push_str(text.as_ref());
					self.str.push_str(RESET);
				} else {
					self.str.push_str(text.as_ref());
				}

				self
			}
		)*
	};
}

	pub struct ColouredStringBuilder {
		str: String,
		use_colours: bool
	}

	impl Default for ColouredStringBuilder {
		fn default() -> Self {
			Self {
				str: Default::default(),
				use_colours: true
			}
		}
	}

	impl ColouredStringBuilder {
		colours! {
			const black = "\x1b[30m";
			const red = "\x1b[31m";
			const green = "\x1b[32m";
			const yellow = "\x1b[33m";
			const blue = "\x1b[34m";
			const purple = "\x1b[35m";
			const cyan = "\x1b[36m";
			const white = "\x1b[37m";
			const grey = "\x1b[90m";
			const red_intense = "\x1b[91m";
			const green_intense = "\x1b[92m";
			const yellow_intense = "\x1b[93m";
			const blue_intense = "\x1b[94m";
			const purple_intense = "\x1b[95m";
			const cyan_intense = "\x1b[96m";
			const white_intense = "\x1b[97m";
		}

		pub fn use_colours(mut self, use_colours: bool) -> Self {
			self.use_colours = use_colours;
			self
		}

		pub fn normal(mut self, text: impl AsRef<str>) -> Self {
			self.str.push_str(text.as_ref());
			self
		}

		pub fn dbg(self, text: impl Debug) -> Self {
			let mut str = String::new();
			let mut fmt = FormattingOptions::default()
				.create_formatter(&mut str);

			text.fmt(&mut fmt).expect("Debug logging failed");

			self.normal(str)
		}

		pub fn now(self) -> Self {
			self.grey(format!("[{now}] ", now = now()))
		}

		pub fn finish(self) -> String {
			self.str
		}

		pub fn print(self) {
			println!("{str}", str = self.str);
		}

		pub fn eprint(self) {
			eprintln!("{str}", str = self.str);
		}
	}

	impl Deref for ColouredStringBuilder {
		type Target = String;

		fn deref(&self) -> &Self::Target {
			&self.str
		}
	}

	impl DerefMut for ColouredStringBuilder {
		fn deref_mut(&mut self) -> &mut Self::Target {
			&mut self.str
		}
	}
}

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {{
		use crate::log::colours::ColouredStringBuilder;
		use std::io::IsTerminal;

		ColouredStringBuilder::default()
			.use_colours(std::io::stderr().is_terminal())
		    .now()
		    .normal(format!($($arg)*))
		    .eprint();
    }};
}

#[macro_export]
macro_rules! warning {
    ($($arg:tt)*) => {{
		use crate::log::colours::ColouredStringBuilder;
		use std::io::IsTerminal;

		ColouredStringBuilder::default()
			.use_colours(std::io::stderr().is_terminal())
		    .now()
		    .yellow("Warning: ")
		    .normal(format!($($arg)*))
		    .eprint();
    }};
}

#[macro_export]
macro_rules! err {
    ($($arg:tt)*) => {{
		use crate::log::colours::ColouredStringBuilder;
		use std::io::IsTerminal;

		ColouredStringBuilder::default()
			.use_colours(std::io::stderr().is_terminal())
			.now()
			.red("Error: ")
			.normal(format ! ($ ( $ arg) * ))
			.eprint();
	}};
}

pub(crate) async fn log(req: Request, next: axum::middleware::Next) -> impl IntoResponse {
	let method = req.method().to_string();
	let path = req.uri().path().to_string();
	let res = next.run(req).await;

	let str = ColouredStringBuilder::default().now();

	let str = match res.status().as_u16() {
		200..300 => str.green(res.status().as_str()),
		300..400 => str.yellow(res.status().as_str()),
		400..500 => str.purple(res.status().as_str()),
		500..600 => str.red(res.status().as_str()),
		_ => str.normal(res.status().as_str()),
	};

	str.normal(" ")
		.normal(method)
		.normal(" ")
		.grey(path)
		.print();

	res
}