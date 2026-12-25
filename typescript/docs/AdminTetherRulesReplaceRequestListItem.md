# AdminTetherRulesReplaceRequestListItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **string** |  | [optional] [default to undefined]
**name** | **string** |  | [default to undefined]
**effect** | **string** | ask: the action waits until a person answers; without an answer in time it is blocked. | [default to undefined]
**enabled** | **boolean** |  | [optional] [default to true]
**severity** | **string** | How serious a match is, for alerts. | [optional] [default to Severity_MEDIUM]
**mode** | **string** | Deny and Ask rules only. monitor: this rule records what it would have done. | [optional] [default to Mode_ENFORCE]
**monitor_until** | **string** | Deny and Ask rules with mode monitor: the day (UTC) from which the rule enforces by itself. | [optional] [default to undefined]
**approver** | **{ [key: string]: any; }** | Ask rules only: who answers. &#x60;{\&quot;type\&quot;:\&quot;admins\&quot;}&#x60; (default), &#x60;{\&quot;type\&quot;:\&quot;user\&quot;,\&quot;user_id\&quot;:\&quot;&lt;id of a user of this organization&gt;\&quot;}&#x60; or &#x60;{\&quot;type\&quot;:\&quot;self\&quot;}&#x60; (the developer confirms in the coding tool). | [optional] [default to undefined]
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
    severity,
    mode,
    monitor_until,
    approver,
    match,
    message,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
