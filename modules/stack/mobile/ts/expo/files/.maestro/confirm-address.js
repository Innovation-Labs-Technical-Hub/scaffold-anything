// Runs in Maestro, on the computer and not on the phone. Waits for the mail to the
// new account, and opens the link in it.

const MAILBOX = 'http://localhost:8025/api/v1';
const query = encodeURIComponent(`to:"${output.email}" subject:"Confirm your e-mail address"`);

let mail;
for (const end = Date.now() + 20_000; !mail && Date.now() < end; )
  mail = json(http.get(`${MAILBOX}/search?query=${query}&limit=1`).body).messages[0];
if (!mail) throw new Error(`no mail to ${output.email}`);

const { Text: text } = json(http.get(`${MAILBOX}/message/${mail.ID}`).body);
const link = /https?:\S+/.exec(text)[0];
const page = http.get(link);
if (!page.ok) throw new Error(`the link answered with ${page.status}`);
