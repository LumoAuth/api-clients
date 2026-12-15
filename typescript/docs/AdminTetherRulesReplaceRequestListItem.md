# AdminTetherRulesReplaceRequestListItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **string** |  | [optional] [default to undefined]
**name** | **string** |  | [default to undefined]
**effect** | **string** |  | [default to undefined]
**enabled** | **boolean** |  | [optional] [default to true]
**match** | **{ [key: string]: Array&lt;string&gt;; }** | tools, capabilities, risks, commands, paths, mcp_servers, repos: lists of text. Every list that is sent must match. | [default to undefined]
**message** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { AdminTetherRulesReplaceRequestListItem } from '@lumoauth/api-client';

const instance: AdminTetherRulesReplaceRequestListItem = {
    id,
    name,
    effect,
    enabled,
    match,
    message,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
