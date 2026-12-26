# Quicksend
A small cli program to send mails directly from your terminal, so you can send quick mails without opening your browser.

```
A cli to send small mails through the terminal

Usage: quicksend [OPTIONS] [TO] [SUBJECT] [CONTENT]

Arguments:
  [TO]       Email address to send the mail to
  [SUBJECT]  Subject of the email
  [CONTENT]  Body of the message

Options:
  -a, --attachment <ATTACHMENT_FILE>  Path to a file to attach in the message
  -u, --using <CREDS>                 Path to a json file with credentials to use for in a message
  -l, --load <CREDS>                  Symlinks a json file with credentials to load local config
  -d, --del                           Deletes symlink in local config
  -h, --help                          Print help
  -V, --version                       Print version
```

It currently works by saving a set of credentials locally as a file, which can be deleted or moved 

## How login works and credentials

The structure of the json file is just a few orguments for the email login.

The `key` parameter refers to an application password, quicksend works by loging in directly into the smtp host, availability for this method may vary depending on the provider. 

```json
{
    "user": "someuser@provider.com",    // Email address
    "key": "INSERT EMAIL ACCESS TOKEN", // Email application key 
    "host": "smtp.example.rah",         // Email hosting provider 
    "port": 465                         // Either 465 or 587
}
```

How you're supposed to set up this file is dependant on the provider, instructions on how to create credentials for most popular email providers are available in this repo in `MakingCredentials`, anyone is invited to add instructions for other providers or update existing ones.

## Setting up and Usage

It is possible to set credentials to be used as the default.
```
quicksend --load path/to/credentials
```

Rather than copying them, this only saves a symlink in local config to the original credentials, so if the original file is deleted or moved it will not be able to send.

If needed you can delete this symlink directly from the cli using `--del`
```
quicksend --del
```

You can also do `--use` to set path of credentials to be used for the current message, intead of loading up new credentials for each email.
```
quicksend someuser45@provider.com "Reminder" "Margaret's birthday is tomorrow!!!" --use ./someCreds.json
```

You can send file attachments with `-a` or `--attachment` 
```
quicksend someuser05@provider.com "Cute" "Look at this funny cat!" -a ~/Pictures/cat.png
```

## Considerations 

The protection of the credential file is up to the user and the file is always set completly locally wherever the user wants, credentials can only be used to send mails, most providers will let you invalidate your key in case the file is somehow stolen, this tool was though for personal use only.

Depending on the provider, there's going to be a limit on how many messages can you send with this method per day depends on your provider, but usually is large enough to not mather.