pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../blocks"
import "../../accounts"
import "../.."
import ".."

// Adding a Home Assistant account, or signing one in again (the
// accounts kit's steps): 1 the server (address and name)
// with Test connection, 2 the sign-in: Home Assistant's own in the browser
// (a long-lived token "Spectra (<host>)" is made) or a pasted long-lived
// token. The service checks it, keeps the token in the keyring and the
// account in home/accounts.json.
//   again:  an account to sign in again (null: a new one)
//   finished(name), cancelled()
AccountServiceAdd {
    id: root

    // "browser" or "token".
    property string method: "browser"

    service: HomeAccounts
    step: again ? 2 : 1
    testStep: 1
    lastStep: 2
    name: again ? again.name : (nameField.text.trim() || "home")
    formValues: ({
            kind: "homeassistant",
            name: name,
            url: urlField.text.trim(),
            method: method,
            token: method === "token" ? tokenField.text.trim() : null
        })
    formKey: JSON.stringify([urlField.text, nameField.text])
    testable: urlField.text.trim() !== ""
    stepReady: step !== 2 || method !== "token" || tokenField.text.trim() !== ""
    stage: step + method
    labels: again ? ["Sign in"] : ["Server", "Sign in"]
    title: again ? "Sign in to " + again.name + (again.login === "needed" ? "" : " again") : "Add a Home Assistant"
    busyText: "Checking with Home Assistant…"
    browserAgain: busy && step === 2 && method === "browser" && signin?.step === "browser" && browserUrl !== ""
    // Waiting on the browser: Cancel and Open the browser again only.
    primaryShown: !(busy && method === "browser")
    primaryText: step === 1 ? "Next" : method === "browser" ? "Sign in with the browser" : again ? "Sign in" : "Add"

    // 1 · The server.
    Column {
        visible: !root.again
        width: parent.width
        spacing: Look.space.md
        enabled: root.step === 1

        Row {
            width: parent.width
            spacing: Look.space.md

            AccountFormField {
                width: (parent.width - Look.space.md) * 2 / 3
                label: "Home Assistant address"
                hint: "https://, or http:// on this machine, the LAN or .local"
                Field {
                    id: urlField
                    width: parent.width
                    fill: Theme.surfaceContainerHighest
                    placeholder: "http://homeassistant.local:8123"
                }
            }
            AccountFormField {
                width: (parent.width - Look.space.md) / 3
                label: "Name"
                Field {
                    id: nameField
                    width: parent.width
                    fill: Theme.surfaceContainerHighest
                    placeholder: "home"
                }
            }
        }
        AccountTestRow {
            add: root
            width: parent.width
            rowShown: root.step === 1
            line: HomeAccounts.checkLine(root.check)
        }
    }

    // 2 · The sign-in.
    Column {
        visible: root.step === 2
        width: parent.width
        spacing: Look.space.md
        enabled: !root.busy

        Grid {
            width: parent.width
            columns: 2
            columnSpacing: Look.space.md
            rowSpacing: Look.space.md

            Repeater {
                model: [
                    {
                        method: "browser",
                        icon: "open_in_browser",
                        text: "In the browser",
                        body: "Sign in to Home Assistant there; Spectra makes its own long-lived token."
                    },
                    {
                        method: "token",
                        icon: "key",
                        text: "Paste a token",
                        body: "A long-lived token from Home Assistant: Profile, Security."
                    }
                ]

                AccountKindTile {
                    required property var modelData
                    width: (root.formWidth - Look.space.md) / 2
                    kind: "homeassistant"
                    icon: modelData.icon
                    title: modelData.text
                    body: modelData.body
                    selected: root.method === modelData.method
                    onClicked: {
                        root.method = modelData.method;
                        root.flow.chose(false);
                    }
                }
            }
        }
        AccountFormField {
            visible: root.method === "token"
            width: parent.width
            label: "Long-lived token"
            hint: "Goes to the keyring, never to a file."
            Field {
                id: tokenField
                width: parent.width
                fill: Theme.surfaceContainerHighest
                password: true
            }
        }
        Label {
            visible: root.method === "browser" && !root.busy
            width: parent.width
            role: "body"
            wrapMode: Text.Wrap
            color: Theme.onSurfaceVariant
            text: "Your browser opens Home Assistant's sign-in. Log in there; it comes back to Spectra by itself, which keeps a token named \"Spectra (this computer)\" in your keyring."
        }
        AccountWait {
            visible: root.busy && root.method === "browser" && root.signin?.step === "browser"
            width: parent.width
            text: "Finish signing in in your browser. Waiting (5 min at most)…"
        }
    }
}
