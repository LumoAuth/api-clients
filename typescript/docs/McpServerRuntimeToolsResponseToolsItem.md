# McpServerRuntimeToolsResponseToolsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **string** |  | [optional] [default to undefined]
**hash** | **string** |  | [optional] [default to undefined]
**approved_hash** | **string** |  | [optional] [default to undefined]
**approved** | **boolean** |  | [optional] [default to undefined]
**grantable** | **boolean** | Only present, as false, for a tool whose name is longer than 80 bytes of UTF-8 or holds \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot; or \&quot;*\&quot;. LumoAuth records such a tool and never approves or grants it. | [optional] [default to undefined]
**not_grantable_reason** | **string** |  | [optional] [default to undefined]
**message** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { McpServerRuntimeToolsResponseToolsItem } from '@lumoauth/api-client';

const instance: McpServerRuntimeToolsResponseToolsItem = {
    name,
    hash,
    approved_hash,
    approved,
    grantable,
    not_grantable_reason,
    message,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
