#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(cargo metadata --no-deps --format-version 1 | jq -er '.packages[] | select(.name == "nsh-form") | .version')
package=$PWD/target/package/nsh-form-$version
if [ ! -d "$package" ]; then
  [ -f "$package.crate" ] || { echo "missing $package.crate; run scripts/publish-crates.sh verify first" >&2; exit 1; }
  tar xzf "$package.crate" -C target/package
fi

app=$(mktemp -d)
trap 'rm -rf "$app"' EXIT
cd "$app"
echo '{ "name": "consumer", "id": "dev.supernsh.consumer", "entry": "App.tsx" }' > nsh.json
cat > App.tsx <<'TSX'
import { mount, Text, View } from "nsh";
import { Input } from "nsh/base";
import { createForm, email, inputProps, minLength, required } from "nsh-form";

type SignIn = { email: string; password: string };

const emailRules = ({ value }: { value: string }) =>
  required("Enter your email")({ value }) ?? email("That is not an email")({ value });
const passwordRules = ({ value }: { value: string }) =>
  required("Enter a password")({ value }) ?? minLength(8, "Too short")({ value });

function Consumer() {
  const form = createForm(() => ({
    defaultValues: { email: "", password: "" } as SignIn,
    onSubmit: ({ value }: { value: SignIn }) => {
      console.log(value.email);
    },
  }));
  return (
    <View class="gap-2 p-4">
      <form.Field name="email" validators={{ onChange: emailRules }}>
        {(field) => <Input accessibilityLabel="Email" {...inputProps(field)} />}
      </form.Field>
      <form.Field name="password" validators={{ onChange: passwordRules }}>
        {(field) => <Input accessibilityLabel="Password" masked {...inputProps(field)} />}
      </form.Field>
      <Text role="button" onPress={() => form.handleSubmit()}>Submit</Text>
    </View>
  );
}

mount(Consumer);
TSX
nsh init .
nsh add --path "$package/tsx"
nsh check
grep -q 'export \* from .*tsx/index' .nsh/types/nsh-form.d.ts
nsh build
sed -i.bak 's/createForm/createFormm/g' App.tsx
if nsh check > check.log 2>&1; then echo "nsh check accepted a misspelled import" >&2; exit 1; fi
grep -q "createFormm" check.log
