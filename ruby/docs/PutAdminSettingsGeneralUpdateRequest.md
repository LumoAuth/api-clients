# LumoAuthApiClient::PutAdminSettingsGeneralUpdateRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **name** | **String** | Name of the organization: one line, 1 to 64 characters, without \&quot;&lt;\&quot;, \&quot;&gt;\&quot; or a link. Aliases: tenantName, display_name, displayName. | [optional] |
| **locale** | **String** | Default language of the hosted pages: en, es, fr, de, pt_BR (pt-BR is accepted too), it, nl, ja or ar. A change also needs the branding.edit permission. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::PutAdminSettingsGeneralUpdateRequest.new(
  name: null,
  locale: en
)
```

