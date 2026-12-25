// Import the key record - Purpose: The result of reading
use crate::checkpoint::ListedKey;
// Import the error types - Purpose: Say what went wrong
use crate::error_model::{Outcome, ResumeError};
// Import the map type - Purpose: Hold the remembered items
use std::collections::HashMap;
// Import the reading traits - Purpose: Read archive entries
use std::io::{Read, Seek};

// Name the largest instruction stream - Purpose: Bound memory use
pub const PICKLE_LISTING_STREAM_LIMIT: u64 = 64 << 20;
// Name the most key paths - Purpose: Bound the report and stop self reference
const PICKLE_LISTING_PATH_LIMIT: usize = 200_000;
// Name the deepest key path - Purpose: Rules need only the upper levels
const PICKLE_LISTING_DEPTH_LIMIT: usize = 6;

// Define an inert item - Purpose: A picture of an object that is never built
enum Node {
    // Hold nothing - Purpose: The empty value
    Nothing,
    // Hold a number or flag - Purpose: Sizes are needed for shapes
    Number(i64),
    // Hold a text - Purpose: Key names
    Text(String),
    // Hold a named but never imported global - Purpose: Recognise tensors and ordered dictionaries
    Global(String),
    // Hold a tuple - Purpose: Arguments and sizes
    Tuple(Vec<usize>),
    // Hold a list - Purpose: Ordered items
    List(Vec<usize>),
    // Hold a dictionary - Purpose: Pairs of key and value
    Dictionary(Vec<(usize, usize)>),
    // Hold an opaque object - Purpose: Keep its shape, whether its real content is left unread, and any keys given to it
    Opaque(Option<Vec<u64>>, bool, Vec<(usize, usize)>),
}

// Define the reading machine - Purpose: Follow the instructions on inert items only
struct Machine<'a> {
    // Hold the stream - Purpose: The instructions
    bytes: &'a [u8],
    // Hold the read position - Purpose: Where the next instruction is
    position: usize,
    // Hold all items - Purpose: Items refer to each other by number
    nodes: Vec<Node>,
    // Hold the stack - Purpose: The instructions work on it
    stack: Vec<usize>,
    // Hold the marks - Purpose: Where each group on the stack begins
    marks: Vec<usize>,
    // Hold the remembered items - Purpose: Later instructions fetch them
    memo: HashMap<u64, usize>,
}

// Define a function that builds the standard failure - Purpose: One message for bad streams
fn pickle_listing_broken() -> ResumeError {
    // Return the error - Purpose: The input cannot be understood
    ResumeError::Unreadable("the pickle stream is damaged or uses an instruction that is not read".to_string())
}

// Implement the machine - Purpose: Small helpers for the instruction loop
impl<'a> Machine<'a> {
    // Take a number of bytes - Purpose: Never read past the end
    fn pickle_listing_take(&mut self, count: usize) -> Outcome<&'a [u8]> {
        // Find the end - Purpose: Guard against overflow
        let end = self.position.checked_add(count).filter(|end| *end <= self.bytes.len()).ok_or_else(pickle_listing_broken)?;
        // Cut the slice - Purpose: The requested bytes
        let slice = &self.bytes[self.position..end];
        // Advance - Purpose: Consume them
        self.position = end;
        // Return them - Purpose: Done
        Ok(slice)
    }

    // Take a little endian number - Purpose: Lengths and indexes
    fn pickle_listing_number(&mut self, width: usize) -> Outcome<u64> {
        // Read the bytes - Purpose: At most eight
        let slice = self.pickle_listing_take(width)?;
        // Combine them - Purpose: Lowest byte first
        Ok(slice.iter().rev().fold(0u64, |total, byte| (total << 8) | u64::from(*byte)))
    }

    // Take a line of text - Purpose: Global names end with a newline
    fn pickle_listing_line(&mut self) -> Outcome<String> {
        // Find the newline - Purpose: It must exist
        let length = self.bytes[self.position..].iter().position(|byte| *byte == b'\n').ok_or_else(pickle_listing_broken)?;
        // Read the line - Purpose: Without the newline
        let text = String::from_utf8_lossy(self.pickle_listing_take(length)?).to_string();
        // Skip the newline - Purpose: Consume it
        self.position += 1;
        // Return the line - Purpose: Done
        Ok(text)
    }

    // Take a counted text - Purpose: A length then that many bytes
    fn pickle_listing_text(&mut self, width: usize) -> Outcome<String> {
        // Read the length - Purpose: Know how much follows
        let length = self.pickle_listing_number(width)? as usize;
        // Read the text - Purpose: Replace bad characters
        Ok(String::from_utf8_lossy(self.pickle_listing_take(length)?).to_string())
    }

    // Add an item and push it - Purpose: The common step
    fn pickle_listing_push(&mut self, node: Node) {
        // Push its number - Purpose: It is the next free one
        self.stack.push(self.nodes.len());
        // Store the item - Purpose: Keep it
        self.nodes.push(node);
    }

    // Pop one item - Purpose: An empty stack is a damaged stream
    fn pickle_listing_pop(&mut self) -> Outcome<usize> {
        // Pop it - Purpose: Report failure when empty
        self.stack.pop().ok_or_else(pickle_listing_broken)
    }

    // Look at the top item - Purpose: Containers are filled in place
    fn pickle_listing_top(&self) -> Outcome<usize> {
        // Return its number - Purpose: Report failure when empty
        self.stack.last().copied().ok_or_else(pickle_listing_broken)
    }

    // Pop everything above the last mark - Purpose: Group instructions use it
    fn pickle_listing_group(&mut self) -> Outcome<Vec<usize>> {
        // Find the mark - Purpose: It must exist and be inside the stack
        let mark = self.marks.pop().filter(|mark| *mark <= self.stack.len()).ok_or_else(pickle_listing_broken)?;
        // Cut the group - Purpose: Remove it from the stack
        Ok(self.stack.split_off(mark))
    }

    // Add pairs to a container - Purpose: Dictionaries and dictionary like objects
    fn pickle_listing_add_pairs(&mut self, items: Vec<usize>) -> Outcome<()> {
        // Find the container - Purpose: It is on top
        let target = self.pickle_listing_top()?;
        // Add to a dictionary or object - Purpose: Anything else is damaged
        match &mut self.nodes[target] {
            // Extend the pairs - Purpose: Key then value
            Node::Dictionary(pairs) | Node::Opaque(_, _, pairs) => pairs.extend(items.chunks_exact(2).map(|pair| (pair[0], pair[1]))),
            // Refuse other targets - Purpose: The stream is wrong
            _ => return Err(pickle_listing_broken()),
        }
        // Finish - Purpose: Done
        Ok(())
    }

    // Add items to a list - Purpose: List filling instructions
    fn pickle_listing_add_items(&mut self, items: Vec<usize>) -> Outcome<()> {
        // Find the container - Purpose: It is on top
        let target = self.pickle_listing_top()?;
        // Extend a list and ignore sets and objects - Purpose: Only lists have paths
        if let Node::List(list) = &mut self.nodes[target] {
            // Extend it - Purpose: Keep order
            list.extend(items);
        }
        // Finish - Purpose: Done
        Ok(())
    }

    // Read a tensor size from arguments - Purpose: Shapes help compare checkpoints
    fn pickle_listing_shape(&self, function: usize, arguments: usize) -> Option<Vec<u64>> {
        // Require a global and a tuple - Purpose: The form a save uses
        let (Node::Global(name), Node::Tuple(items)) = (&self.nodes[function], &self.nodes[arguments]) else { return None };
        // Unwrap a parameter - Purpose: Its first argument already has the shape
        if name.ends_with("_rebuild_parameter") {
            // Copy the shape - Purpose: From the inner tensor
            return match &self.nodes[*items.first()?] { Node::Opaque(shape, _, _) => shape.clone(), _ => None };
        }
        // Require a tensor builder - Purpose: Other calls have no shape
        if !name.ends_with("_rebuild_tensor_v2") {
            // Give up - Purpose: Not a tensor
            return None;
        }
        // Read the size tuple - Purpose: The third argument
        let Node::Tuple(sizes) = &self.nodes[*items.get(2)?] else { return None };
        // Convert every size - Purpose: All must be numbers
        sizes.iter().map(|size| match self.nodes[*size] { Node::Number(number) => u64::try_from(number).ok(), _ => None }).collect()
    }

    // Stand in for a call without calling anything - Purpose: Only the name decides the picture
    fn pickle_listing_call(&mut self, function: usize, arguments: usize) {
        // Recognise dictionary makers - Purpose: Their pairs are keys
        let dictionary = matches!(&self.nodes[function], Node::Global(name) if name == "collections.OrderedDict" || name == "collections.defaultdict");
        // Decide whether the call argument carries real state this tool does not read - Purpose: Only a call with no arguments can later be found truly empty
        let untracked = !matches!(&self.nodes[arguments], Node::Tuple(items) if items.is_empty());
        // Push the picture - Purpose: A dictionary or an opaque object
        let node = if dictionary { Node::Dictionary(Vec::new()) } else { Node::Opaque(self.pickle_listing_shape(function, arguments), untracked, Vec::new()) };
        // Store it - Purpose: On the stack
        self.pickle_listing_push(node);
    }

    // Follow every instruction - Purpose: Return the number of the final item
    fn pickle_listing_run(&mut self) -> Outcome<usize> {
        // Repeat until the stop instruction - Purpose: One instruction per turn
        loop {
            // Read the instruction - Purpose: One byte
            let code = self.pickle_listing_take(1)?[0];
            // Act on it - Purpose: Only inert effects
            match code {
                // Stop and answer - Purpose: The top item is the whole object
                b'.' => return self.pickle_listing_pop(),
                // Skip the protocol number - Purpose: No effect
                0x80 => { self.pickle_listing_take(1)?; }
                // Skip the frame length - Purpose: No effect
                0x95 => { self.pickle_listing_take(8)?; }
                // Remember a mark - Purpose: A group begins
                b'(' => self.marks.push(self.stack.len()),
                // Drop one item - Purpose: As instructed
                b'0' => { self.pickle_listing_pop()?; }
                // Drop a group - Purpose: As instructed
                b'1' => { self.pickle_listing_group()?; }
                // Repeat the top item - Purpose: As instructed
                b'2' => { let top = self.pickle_listing_top()?; self.stack.push(top); }
                // Push nothing - Purpose: The empty value
                b'N' => self.pickle_listing_push(Node::Nothing),
                // Push true - Purpose: A flag
                0x88 => self.pickle_listing_push(Node::Number(1)),
                // Push false - Purpose: A flag
                0x89 => self.pickle_listing_push(Node::Number(0)),
                // Push a four byte number - Purpose: Signed
                b'J' => { let number = self.pickle_listing_number(4)? as u32 as i32; self.pickle_listing_push(Node::Number(number.into())); }
                // Push a one byte number - Purpose: Unsigned
                b'K' => { let number = self.pickle_listing_number(1)?; self.pickle_listing_push(Node::Number(number as i64)); }
                // Push a two byte number - Purpose: Unsigned
                b'M' => { let number = self.pickle_listing_number(2)?; self.pickle_listing_push(Node::Number(number as i64)); }
                // Push a long number - Purpose: Keep it when it fits
                0x8a => { let length = self.pickle_listing_number(1)? as usize; let number = if length <= 8 { self.pickle_listing_number(length)? as i64 } else { self.pickle_listing_take(length)?; 0 }; self.pickle_listing_push(Node::Number(number)); }
                // Skip a fraction - Purpose: Its value is not needed
                b'G' => { self.pickle_listing_take(8)?; self.pickle_listing_push(Node::Number(0)); }
                // Push a short text - Purpose: One byte length
                0x8c | b'U' => { let text = self.pickle_listing_text(1)?; self.pickle_listing_push(Node::Text(text)); }
                // Push a text - Purpose: Four byte length
                b'X' | b'T' => { let text = self.pickle_listing_text(4)?; self.pickle_listing_push(Node::Text(text)); }
                // Push a very long text - Purpose: Eight byte length
                0x8d => { let text = self.pickle_listing_text(8)?; self.pickle_listing_push(Node::Text(text)); }
                // Skip short raw bytes - Purpose: Content is not needed
                b'C' => { self.pickle_listing_text(1)?; self.pickle_listing_push(Node::Opaque(None, true, Vec::new())); }
                // Skip raw bytes - Purpose: Content is not needed
                b'B' => { self.pickle_listing_text(4)?; self.pickle_listing_push(Node::Opaque(None, true, Vec::new())); }
                // Skip long raw bytes - Purpose: Content is not needed
                0x8e | 0x96 => { self.pickle_listing_text(8)?; self.pickle_listing_push(Node::Opaque(None, true, Vec::new())); }
                // Push an empty dictionary - Purpose: Filled later
                b'}' => self.pickle_listing_push(Node::Dictionary(Vec::new())),
                // Push an empty list or set - Purpose: Filled later
                b']' | 0x8f => self.pickle_listing_push(Node::List(Vec::new())),
                // Push an empty tuple - Purpose: No arguments
                b')' => self.pickle_listing_push(Node::Tuple(Vec::new())),
                // Build a tuple from a group - Purpose: Variable length
                b't' => { let items = self.pickle_listing_group()?; self.pickle_listing_push(Node::Tuple(items)); }
                // Build a list from a group - Purpose: Variable length
                b'l' | 0x91 => { let items = self.pickle_listing_group()?; self.pickle_listing_push(Node::List(items)); }
                // Build a dictionary from a group - Purpose: Pairs
                b'd' => { let items = self.pickle_listing_group()?; let pairs = items.chunks_exact(2).map(|pair| (pair[0], pair[1])).collect(); self.pickle_listing_push(Node::Dictionary(pairs)); }
                // Build a short tuple - Purpose: One to three items
                0x85..=0x87 => { let mut items = Vec::new(); for _ in 0x84..code { items.push(self.pickle_listing_pop()?); } items.reverse(); self.pickle_listing_push(Node::Tuple(items)); }
                // Append one item - Purpose: List filling
                b'a' => { let item = self.pickle_listing_pop()?; self.pickle_listing_add_items(vec![item])?; }
                // Append a group - Purpose: List filling
                b'e' | 0x90 => { let items = self.pickle_listing_group()?; self.pickle_listing_add_items(items)?; }
                // Set one pair - Purpose: Dictionary filling
                b's' => { let value = self.pickle_listing_pop()?; let key = self.pickle_listing_pop()?; self.pickle_listing_add_pairs(vec![key, value])?; }
                // Set a group of pairs - Purpose: Dictionary filling
                b'u' => { let items = self.pickle_listing_group()?; self.pickle_listing_add_pairs(items)?; }
                // Note a global by name only - Purpose: Nothing is imported
                b'c' => { let module = self.pickle_listing_line()?; let name = self.pickle_listing_line()?; self.pickle_listing_push(Node::Global(format!("{module}.{name}"))); }
                // Note a global named on the stack - Purpose: Nothing is imported
                0x93 => { let name = self.pickle_listing_pop()?; let module = self.pickle_listing_pop()?; let joined = match (&self.nodes[module], &self.nodes[name]) { (Node::Text(module), Node::Text(name)) => format!("{module}.{name}"), _ => return Err(pickle_listing_broken()) }; self.pickle_listing_push(Node::Global(joined)); }
                // Stand in for a call - Purpose: Nothing is called
                b'R' | 0x81 => { let arguments = self.pickle_listing_pop()?; let function = self.pickle_listing_pop()?; self.pickle_listing_call(function, arguments); }
                // Stand in for a call with named arguments - Purpose: Nothing is called
                0x92 => { self.pickle_listing_pop()?; let arguments = self.pickle_listing_pop()?; let function = self.pickle_listing_pop()?; self.pickle_listing_call(function, arguments); }
                // Stand in for an old style construction - Purpose: Nothing is constructed
                b'i' => { self.pickle_listing_line()?; self.pickle_listing_line()?; self.pickle_listing_group()?; self.pickle_listing_push(Node::Opaque(None, true, Vec::new())); }
                // Stand in for an old style object - Purpose: Nothing is constructed
                b'o' => { self.pickle_listing_group()?; self.pickle_listing_push(Node::Opaque(None, true, Vec::new())); }
                // Ignore the state given to an object except its keys - Purpose: Custom state is never run
                b'b' => {
                    let state = self.pickle_listing_pop()?;
                    // Read the keys a plain dictionary state gives, or both halves of a slots state - Purpose: __setstate__'s own default accepts either shape
                    let (pairs, unread) = match &self.nodes[state] {
                        // A plain dictionary - Purpose: Every key is read
                        Node::Dictionary(pairs) => (pairs.clone(), false),
                        // The two part form a class with __slots__ writes - Purpose: dict_state, slots_state
                        Node::Tuple(items) if items.len() == 2 => {
                            // Collect pairs from whichever half is itself a dictionary - Purpose: None stands for no plain attributes
                            let mut pairs = Vec::new();
                            // Note whether a half holds something this tool cannot read as pairs - Purpose: Never call that emptiness
                            let mut unread = false;
                            // Visit both halves - Purpose: Either may hold attributes
                            for item in items { match &self.nodes[*item] { Node::Dictionary(found) => pairs.extend(found.clone()), Node::Nothing => {} _ => unread = true } }
                            (pairs, unread)
                        }
                        // Anything else is a custom __getstate__ result this tool does not model - Purpose: Never call that emptiness either
                        Node::Nothing => (Vec::new(), false),
                        _ => (Vec::new(), true),
                    };
                    // Apply what was read, and mark the target unread when something was not - Purpose: A real but unmodeled state must never pass as empty
                    let target = self.pickle_listing_top()?;
                    if let Node::Opaque(_, untracked, known) = &mut self.nodes[target] { known.extend(pairs); *untracked = *untracked || unread; }
                }
                // Stand in for a stored tensor block - Purpose: The block is never read
                b'Q' => { self.pickle_listing_pop()?; self.pickle_listing_push(Node::Opaque(None, true, Vec::new())); }
                // Stand in for a stored block named by a line - Purpose: Old text form
                b'P' => { self.pickle_listing_line()?; self.pickle_listing_push(Node::Opaque(None, true, Vec::new())); }
                // Fetch a remembered item - Purpose: One or four byte index
                b'h' | b'j' => { let index = self.pickle_listing_number(if code == b'h' { 1 } else { 4 })?; let item = *self.memo.get(&index).ok_or_else(pickle_listing_broken)?; self.stack.push(item); }
                // Remember the top item - Purpose: One or four byte index
                b'q' | b'r' => { let index = self.pickle_listing_number(if code == b'q' { 1 } else { 4 })?; let top = self.pickle_listing_top()?; self.memo.insert(index, top); }
                // Remember with the next index - Purpose: Newer form
                0x94 => { let index = self.memo.len() as u64; let top = self.pickle_listing_top()?; self.memo.insert(index, top); }
                // Refuse anything else - Purpose: Never guess
                _ => return Err(pickle_listing_broken()),
            }
        }
    }

    // List the key paths below an item - Purpose: Turn the picture into names
    fn pickle_listing_walk(&self, item: usize, prefix: &str, depth: usize, keys: &mut Vec<ListedKey>) -> Outcome<()> {
        // Stop below the depth limit - Purpose: Also ends self reference
        if depth >= PICKLE_LISTING_DEPTH_LIMIT {
            // Stop here - Purpose: Deeper names are not listed
            return Ok(());
        }
        // Find the children - Purpose: Only containers have names
        let children: Vec<(String, usize)> = match &self.nodes[item] {
            // Name pairs by their keys - Purpose: Text and number keys only
            Node::Dictionary(pairs) | Node::Opaque(_, _, pairs) => pairs.iter().filter_map(|(key, value)| match &self.nodes[*key] { Node::Text(text) => Some((text.clone(), *value)), Node::Number(number) => Some((number.to_string(), *value)), _ => None }).collect(),
            // Name list items by position - Purpose: Optimizer state lists
            Node::List(items) => items.iter().enumerate().map(|(index, value)| (index.to_string(), *value)).collect(),
            // Name nothing else - Purpose: Leaves
            _ => Vec::new(),
        };
        // Record every child - Purpose: Path, emptiness, and shape
        for (name, child) in children {
            // Refuse endless output - Purpose: Bound the work
            if keys.len() >= PICKLE_LISTING_PATH_LIMIT {
                // Report it - Purpose: The input is not a sane checkpoint
                return Err(ResumeError::Unreadable("the checkpoint holds too many keys".to_string()));
            }
            // Join the path - Purpose: Names separated by dots
            let path = if prefix.is_empty() { name } else { format!("{prefix}.{name}") };
            // Decide whether it holds nothing - Purpose: Empty parts count as missing
            let empty = match &self.nodes[child] { Node::Nothing => true, Node::Dictionary(pairs) => pairs.is_empty(), Node::List(items) | Node::Tuple(items) => items.is_empty(), Node::Opaque(shape, untracked, pairs) => !untracked && shape.is_none() && pairs.is_empty(), _ => false };
            // Take the shape of a tensor - Purpose: Used when comparing checkpoints
            let shape = match &self.nodes[child] { Node::Opaque(shape, _, _) => shape.clone(), _ => None };
            // Store the record - Purpose: Part of the listing
            keys.push(ListedKey { path: path.clone(), empty, shape });
            // Go deeper - Purpose: Nested names
            self.pickle_listing_walk(child, &path, depth + 1, keys)?;
        }
        // Finish the item - Purpose: Done
        Ok(())
    }
}

// Define a function that reads key names from a stream - Purpose: Nothing is ever imported or called
pub fn pickle_listing_read_stream(bytes: &[u8]) -> Outcome<Vec<ListedKey>> {
    // Set up the machine - Purpose: Empty state
    let mut machine = Machine { bytes, position: 0, nodes: Vec::new(), stack: Vec::new(), marks: Vec::new(), memo: HashMap::new() };
    // Follow the instructions - Purpose: Find the final item
    let root = machine.pickle_listing_run()?;
    // Start the key list - Purpose: Filled by the walk
    let mut keys = Vec::new();
    // Walk the picture - Purpose: Collect the paths
    machine.pickle_listing_walk(root, "", 0, &mut keys)?;
    // Return the keys - Purpose: Done
    Ok(keys)
}

// Define a function that reads a PyTorch archive - Purpose: Only the structure entry is opened
pub fn pickle_listing_read_archive<R: Read + Seek>(reader: R) -> Outcome<Vec<ListedKey>> {
    // Open the archive directory - Purpose: A damaged archive is unreadable
    let mut archive = zip::ZipArchive::new(reader).map_err(|error| ResumeError::Unreadable(format!("damaged archive: {error}")))?;
    // Find the structure entry - Purpose: It may sit inside a folder
    let name = archive.file_names().filter(|name| *name == "data.pkl" || name.ends_with("/data.pkl")).min().map(str::to_string);
    // Return no keys for other archives - Purpose: They are not saved objects
    let Some(name) = name else { return Ok(Vec::new()) };
    // Open the entry - Purpose: Read the stream
    let entry = archive.by_name(&name).map_err(|error| ResumeError::Unreadable(format!("damaged archive: {error}")))?;
    // Prepare the buffer - Purpose: Hold the stream
    let mut bytes = Vec::new();
    // Read with a limit - Purpose: Ignore any false size claim
    entry.take(PICKLE_LISTING_STREAM_LIMIT + 1).read_to_end(&mut bytes).map_err(|error| ResumeError::Unreadable(format!("damaged archive: {error}")))?;
    // Refuse an oversized stream - Purpose: Bound memory use
    if bytes.len() as u64 > PICKLE_LISTING_STREAM_LIMIT {
        // Report it - Purpose: The limit is documented
        return Err(ResumeError::Unreadable("the pickle stream is larger than the limit".to_string()));
    }
    // Read the keys - Purpose: Without unpickling
    pickle_listing_read_stream(&bytes)
}
