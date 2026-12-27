import { mount, Text, View } from "nsh";
import { Input } from "nsh/base";
import { createForm, email, inputProps, required } from "nsh-form";

function SignIn() {
  const form = createForm(() => ({
    defaultValues: { email: "" },
    onSubmit: ({ value }) => {
      console.log("signed in", value.email);
    },
  }));

  return (
    <View class="gap-2 p-4">
      <form.Field
        name="email"
        validators={{ onChange: ({ value }) => required("Enter your email")({ value }) ?? email("Not an email")({ value }) }}
      >
        {(field) => (
          <View class="gap-1">
            <Input placeholder="Email" {...inputProps(field)} />
            <If when={field().state.meta.errors[0]}>{(message) => <Text>{String(message())}</Text>}</If>
          </View>
        )}
      </form.Field>
      <Text role="button" onPress={() => form.handleSubmit()}>Sign in</Text>
    </View>
  );
}

mount(SignIn);
