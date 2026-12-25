# LumoAuthApiClient::AdminActionRecordsExportResponseRecordsItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **seq** | **Integer** |  | [optional] |
| **jws** | **String** | The signed record (typ lumo-action-record+jws). | [optional] |
| **payload** | **String** | Only for a record that still waits for its signature: the canonical JSON. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminActionRecordsExportResponseRecordsItem.new(
  seq: null,
  jws: null,
  payload: null
)
```

