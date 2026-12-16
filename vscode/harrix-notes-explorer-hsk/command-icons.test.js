const assert = require('node:assert/strict');
const test = require('node:test');
const { commands, configuration, menus } = require('./package.json').contributes;

const setting = 'harrixNotesExplorerHsk.useLucideIcons';
const byId = new Map(commands.map((command) => [command.command, command]));

test('Lucide stays enabled by default and alternative icons do not duplicate palette entries', () => {
  assert.equal(configuration.properties[setting].type, 'boolean');
  assert.equal(configuration.properties[setting].default, true);
  assert.equal(byId.size, commands.length);
  for (const { command, icon, title } of commands.filter((item) => item.command.endsWith('.defaultIcon'))) {
    const original = byId.get(command.slice(0, -'.defaultIcon'.length));
    assert.equal(title, original.title);
    assert.match(icon, /^\$\([\w-]+\)$/);
    assert.match(original.icon.light, /lucide\/.+\.light\.svg$/);
    assert.match(original.icon.dark, /lucide\/.+\.svg$/);
    assert.deepEqual(
      menus.commandPalette.filter((item) => item.command === command),
      [{ command, when: 'false' }],
    );
  }
});

for (const [menu, group] of [
  ['view/title', 'navigation'],
  ['editor/title', 'navigation'],
  ['view/item/context', 'inline'],
]) {
  test(`${menu}: icon variants have mutually exclusive visibility and keep button positions`, () => {
    const buttons = menus[menu].filter((item) => item.group?.split('@')[0] === group);
    const originals = buttons.filter((item) => !item.command.endsWith('.defaultIcon'));
    assert.ok(originals.length > 0);
    assert.equal(buttons.length, originals.length * 2);
    for (const item of originals) {
      assert.ok(item.when.startsWith(`config.${setting} && `));
      const command = `${item.command}.defaultIcon`;
      assert.ok(byId.has(command));
      assert.deepEqual(
        buttons.find((button) => button.command === command),
        { ...item, command, when: `!${item.when}` },
      );
    }
  });
}
