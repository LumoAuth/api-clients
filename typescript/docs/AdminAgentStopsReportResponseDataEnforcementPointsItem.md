# AdminAgentStopsReportResponseDataEnforcementPointsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **string** |  | [optional] [default to undefined]
**name** | **string** |  | [optional] [default to undefined]
**state** | **string** | enforced: LumoAuth itself. confirmed: the point asked LumoAuth after the stop. until_token_expiry: it held a live token and has not asked since. not_asked_since: no live token and no question since the stop. | [optional] [default to undefined]
**last_checked_at** | **string** |  | [optional] [default to undefined]
**token_expires_at** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { AdminAgentStopsReportResponseDataEnforcementPointsItem } from '@lumoauth/api-client';

const instance: AdminAgentStopsReportResponseDataEnforcementPointsItem = {
    type,
    name,
    state,
    last_checked_at,
    token_expires_at,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
