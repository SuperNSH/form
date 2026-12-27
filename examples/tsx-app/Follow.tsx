import { host, type JSX, mount, signal, Text, View } from "nsh";
import {
  Calendar,
  Checkbox,
  ColorPicker,
  ColorSlider,
  Combobox,
  DatePicker,
  Editor,
  Input,
  OtpInput,
  Radio,
  RadioGroup,
  Select,
  Slider,
  Switch,
  TimeField,
  Toggle,
} from "nsh/base";
import {
  calendarProps,
  checkboxProps,
  colorPickerProps,
  comboboxProps,
  createForm,
  datePickerProps,
  editorProps,
  email,
  inputProps,
  max,
  min,
  otpInputProps,
  radioProps,
  selectProps,
  sliderProps,
  switchProps,
  timeFieldProps,
  toggleButtonProps,
  url,
  type AnyFieldApi,
} from "nsh-form";

const items = [
  { value: "rust", title: "Rust" },
  { value: "swift", title: "Swift" },
];

const controls: Record<string, (field: () => AnyFieldApi) => JSX.Element> = {
  checkbox: (field) => <Checkbox accessibilityLabel="Terms" {...checkboxProps(field)} />,
  switch: (field) => <Switch accessibilityLabel="Notify" {...switchProps(field)} />,
  toggle: (field) => (
    <Toggle accessibilityLabel="Bold" {...toggleButtonProps(field)}>
      <Text>Bold</Text>
    </Toggle>
  ),
  radio: (field) => (
    <RadioGroup>
      <Radio accessibilityLabel="Small" {...radioProps(field, true)}>
        <Text>Small</Text>
      </Radio>
    </RadioGroup>
  ),
  select: (field) => <Select accessibilityLabel="Plan" trigger={<Text role="button">Choose</Text>} items={items} {...selectProps(field)} />,
  combobox: (field) => <Combobox accessibilityLabel="Tags" triggerButton={<Text>Pick</Text>} items={items} multiple {...comboboxProps(field)} />,
  slider: (field) => (
    <Slider accessibilityLabel="Volume" trackClass="w-64 h-4 bg-muted" thumbClass="size-5 bg-background" {...sliderProps(field)} />
  ),
  calendar: (field) => <Calendar {...calendarProps(field)} />,
  date: (field) => <DatePicker trigger={<Text role="button">Pick date</Text>} {...datePickerProps(field)} />,
  time: (field) => <TimeField accessibilityLabel="Time" {...timeFieldProps(field)} />,
  color: (field) => (
    <ColorPicker {...colorPickerProps(field)}>
      <ColorSlider channel="hue" accessibilityLabel="Hue" trackClass="w-48 h-4 bg-muted" thumbClass="size-3 bg-background" />
    </ColorPicker>
  ),
};

function BlurScreen() {
  const control = controls[String(host.params.control)];
  const form = createForm(() => ({ defaultValues: { value: null as unknown, other: "" } }));
  return (
    <View class="gap-2 p-4">
      <form.Field name="value" validators={{ onSubmit: () => "Needed" }}>
        {(field) => (
          <View class="gap-1">
            {control(field)}
            <Text>{`blurred ${field().state.meta.isBlurred}`}</Text>
          </View>
        )}
      </form.Field>
      <form.Field name="other">{(field) => <Input testID="other" accessibilityLabel="Other" {...inputProps(field)} />}</form.Field>
      <Text role="button" onPress={() => form.handleSubmit()}>
        Save
      </Text>
    </View>
  );
}

function EmptyScreen() {
  const form = createForm(() => ({
    defaultValues: {
      otp: null as string | null,
      code: null as string | null,
      picked: null as string[] | null,
      volume: null as number | null,
      time: null as string | null,
      swatch: null as string | null,
    },
  }));
  return (
    <View class="gap-2 p-4">
      <form.Field name="otp">
        {(field) => <OtpInput length={6} accessibilityLabel="Code" cellStyle={{ width: 30, height: 40 }} {...otpInputProps(field)} />}
      </form.Field>
      <form.Field name="code">
        {(field) => (
          <View testID="editor" class="w-96 h-40">
            <Editor accessibilityLabel="Editor" {...editorProps(field)} />
          </View>
        )}
      </form.Field>
      <form.Field name="picked">{(field) => controls.combobox(field)}</form.Field>
      <form.Field name="volume">{(field) => controls.slider(field)}</form.Field>
      <form.Field name="time">{(field) => controls.time(field)}</form.Field>
      <form.Field name="swatch">{(field) => controls.color(field)}</form.Field>
      <form.Subscribe selector={(state) => JSON.stringify(state.values)}>{(values) => <Text testID="values">{`values ${values()}`}</Text>}</form.Subscribe>
      <Text role="button" onPress={() => form.reset()}>
        Reset
      </Text>
    </View>
  );
}

function EditorScreen() {
  const form = createForm(() => ({ defaultValues: { code: "hello" } }));
  return (
    <View class="gap-2 p-4">
      <form.Field name="code">
        {(field) => (
          <View testID="editor" class="w-96 h-40">
            <Editor accessibilityLabel="Editor" {...editorProps(field)} />
          </View>
        )}
      </form.Field>
      <form.Subscribe selector={(state) => state.values.code}>{(code) => <Text testID="value">{`value ${code()}`}</Text>}</form.Subscribe>
      <Text role="button" onPress={() => form.reset()}>
        Reset
      </Text>
    </View>
  );
}

function RaceScreen() {
  const saved = signal(0);
  const form = createForm(() => ({
    defaultValues: { name: "" },
    onSubmit: () => saved.update((n) => n + 1),
  }));
  return (
    <View class="gap-2 p-4">
      <form.Field
        name="name"
        validators={{
          onChangeAsync: async ({ value }) => {
            await new Promise((done) => setTimeout(done, 1000));
            return value === "taken" ? "Already taken" : undefined;
          },
        }}
      >
        {(field) => <Input testID="name" accessibilityLabel="Name" {...inputProps(field)} />}
      </form.Field>
      <form.Subscribe selector={(state) => state.isSubmitting}>{(busy) => <Text>{`submitting ${busy()}`}</Text>}</form.Subscribe>
      <Text>{`saved ${saved()}`}</Text>
      <Text role="button" onPress={() => form.handleSubmit()}>
        Save
      </Text>
    </View>
  );
}

function RulesScreen() {
  const failing = (rule: (props: { value: string }) => string | undefined, cases: [string, boolean][]) =>
    JSON.stringify(cases.filter(([value, passes]) => (rule({ value }) === undefined) !== passes).map(([value]) => value));
  const emails: [string, boolean][] = [
    ["", true],
    ["a@b.co", true],
    ["a.b+c@d.e.co", true],
    ["a b@c.de", false],
    ["a@c d.de", false],
    [" a@b.co", false],
    ["a@b", false],
    ["a@@b.co", false],
    ["a@b..co", false],
    ["@b.co", false],
  ];
  const urls: [string, boolean][] = [
    ["", true],
    ["http://x.com", true],
    ["HTTP://x.com", true],
    ["Https://x.com/a?b#c", true],
    ["http://user:pw@host:8080/p", true],
    ["http://[::1]:3000/", true],
    ["http://localhost", true],
    ["http://:80", false],
    ["http://x.com:port", false],
    ["http://x.com:70000", false],
    ["http://", false],
    ["http://.x.com", false],
    ["http://a b.com", false],
    ["http:x.com", false],
    ["ftp://x.com", false],
    ["x.com", false],
  ];
  const numbers = [min(1, "low")({ value: null }), max(10, "high")({ value: null }), max(10, "high")({ value: 10 }), max(10, "high")({ value: 11 })];
  return (
    <View class="gap-2 p-4">
      <Text>{`email ${failing(email("bad"), emails)}`}</Text>
      <Text>{`url ${failing(url("bad"), urls)}`}</Text>
      <Text>{`numbers ${JSON.stringify(numbers)}`}</Text>
    </View>
  );
}

const screens: Record<string, () => JSX.Element> = {
  blur: BlurScreen,
  empty: EmptyScreen,
  editor: EditorScreen,
  race: RaceScreen,
  rules: RulesScreen,
};

function Follow() {
  const Screen = screens[String(host.params.screen)];
  return <Screen />;
}

mount(Follow);
