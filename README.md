# miniserve-rs
Small HTTP web server to serve static files.

Perfect 👌 Here’s a **step-by-step roadmap** for building **miniserve-rs** (Phase 1: the manual server). Use this as a checklist — each step will stretch different parts of your Rust skills:

---

## 🛠️ Step-by-Step Roadmap

### **Step 1 – Project setup**

* Create a new binary project:

  ```bash
  cargo new miniserve-rs
  ```
* Inside `main.rs`, print `"Starting miniserve-rs..."` just to check everything runs.

---

### **Step 2 – Basic TCP server**

* Use `std::net::TcpListener` to bind to `127.0.0.1:7878`.
* Accept incoming `TcpStream`s in a loop.
* Print something when a client connects.
  👉 Skills: ownership of sockets, handling blocking I/O.

---

### **Step 3 – Read raw HTTP request**

* Read from the `TcpStream` into a buffer (`[u8; 1024]`).
* Convert it to a `String` (watch out for UTF-8).
* Print the raw request text to the terminal.
  👉 Skills: byte/string conversion, error handling with `Result`.

---

### **Step 4 – Send back a hardcoded HTTP response**

* Write a static response, e.g.:

  ```http
  HTTP/1.1 200 OK\r\n
  Content-Type: text/html\r\n
  Content-Length: 13\r\n
  \r\n
  Hello, world!
  ```
* Send this string back over the `TcpStream`.
  👉 Skills: writing to sockets, formatting responses.

---

### **Step 5 – Parse the request line**

* Extract the first line from the request (`GET / HTTP/1.1`).
* Parse the method (`GET`), path (`/`), and version (`HTTP/1.1`).
* Print them out for now.
  👉 Skills: string splitting, struct to hold parsed data.

---

### **Step 6 – Serve different responses**

* If the path is `/`, return “Hello, world!”.
* If the path is `/bye`, return “Goodbye!”.
* For any other path, return a 404 page.
  👉 Skills: branching, mapping requests to responses.

---

### **Step 7 – Serve static files**

* Put an `index.html` in your project folder.
* Read it with `std::fs::read_to_string`.
* Return its contents when path is `/`.
  👉 Skills: file I/O, working with filesystem paths.

---

### **Step 8 – Handle multiple clients**

* Wrap your request-handling code in a function.
* Spawn a new thread (`std::thread::spawn`) per connection.
* Test by hitting the server from two browser tabs.
  👉 Skills: concurrency, `move` closures, ownership across threads.

---

### **Step 9 – Clean shutdown & error handling**

* Gracefully handle errors with `?` and `Result`.
* Log errors instead of panicking.
* Optionally: add a `Ctrl+C` handler (`ctrlc` crate) to stop the server cleanly.
  👉 Skills: idiomatic error handling in Rust.

---

### **Step 10 – Optional extras (if you’re motivated)**

* Add a simple config file (`config.toml`) with port and root directory.
* Add a `--port` CLI argument (`clap` crate).
* Implement a tiny router (struct that maps routes to handler functions).

---

⚡ After these 10 steps, you’ll have a working HTTP server **built from scratch** — and you’ll deeply understand sockets, parsing, and ownership in Rust.

---

👉 Do you want me to also give you a **suggested order of commits** (like how to break each step into Git commits), so your repo shows a clean progression of learning?
