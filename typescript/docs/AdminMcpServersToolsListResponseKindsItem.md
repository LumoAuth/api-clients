# AdminMcpServersToolsListResponseKindsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**kind** | **string** |  | [optional] [default to undefined]
**label** | **string** |  | [optional] [default to undefined]
**meaning** | **string** |  | [optional] [default to undefined]
**effects** | **Array&lt;string&gt;** | The rule values that the kind may have. | [optional] [default to undefined]
**follows_write** | **boolean** | True for execute, external and admin: the kind uses the rule for write while it has no rule of its own. | [optional] [default to undefined]
**rule** | **string** | The rule of the kind on this server now. | [optional] [default to undefined]

## Example

```typescript
import { AdminMcpServersToolsListResponseKindsItem } from '@lumoauth/api-client';

const instance: AdminMcpServersToolsListResponseKindsItem = {
    kind,
    label,
    meaning,
    effects,
    follows_write,
    rule,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
