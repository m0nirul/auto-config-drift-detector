# Auto Config Drift Detector

Auto-config-drift-detector is a tool to automatically detect configuration drift in your infrastructure. It supports alerting and notifications and integrates with popular configuration management tools.

## Features
- **Configuration drift detection**: Automatically detect changes in your configuration files.
- **Alerting and notifications**: Get notified when configuration drift is detected.
- **Integration with popular configuration management tools**: Seamlessly integrate with tools like Ansible, Puppet, and Chef.

## Integration

### Ansible
To integrate with Ansible, add the following to your playbook:
```yaml
- name: Detect configuration drift
  hosts: all
  tasks:
    - name: Run drift detector
      command: auto-config-drift-detector detect
```

### Puppet
To integrate with Puppet, add the following to your manifest:
```puppet
exec { 'detect-config-drift':
  command => '/usr/local/bin/auto-config-drift-detector detect',
  path    => [ '/usr/local/bin' ],
}
```

### Chef
To integrate with Chef, add the following to your recipe:
```ruby
execute 'detect-config-drift' do
  command '/usr/local/bin/auto-config-drift-detector detect'
end
```

## Configuration
The tool can be configured using the `config/alerting.toml` file. See the [configuration guide](config/alerting.toml) for more details.

## Contributing
Contributions are welcome! Please open an issue or submit a pull request.
