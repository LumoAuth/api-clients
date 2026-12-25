# JitPendingRequestResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**request_id** | **string** |  | [optional] [default to undefined]
**agent_id** | **string** |  | [optional] [default to undefined]
**agent_name** | **string** |  | [optional] [default to undefined]
**agent** | **object** |  | [optional] [default to undefined]
**task_id** | **string** |  | [optional] [default to undefined]
**authorization_details** | **object** |  | [optional] [default to undefined]
**justification** | **string** |  | [optional] [default to undefined]
**risk_level** | **string** |  | [optional] [default to undefined]
**on_behalf_of** | **string** |  | [optional] [default to undefined]
**delegation_consent_required** | **boolean** |  | [optional] [default to undefined]
**your_consent_required** | **boolean** |  | [optional] [default to undefined]
**can_decide** | **boolean** | Whether an approve or deny by the caller would be accepted now. | [optional] [default to undefined]
**reason** | **string** | Why the caller cannot decide the request; null when &#x60;can_decide&#x60; is true. | [optional] [default to undefined]
**reason_description** | **string** |  | [optional] [default to undefined]
**requested_ttl** | **number** |  | [optional] [default to undefined]
**created_at** | **string** |  | [optional] [default to undefined]
**expires_at** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { JitPendingRequestResponse } from '@lumoauth/api-client';

const instance: JitPendingRequestResponse = {
    request_id,
    agent_id,
    agent_name,
    agent,
    task_id,
    authorization_details,
    justification,
    risk_level,
    on_behalf_of,
    delegation_consent_required,
    your_consent_required,
    can_decide,
    reason,
    reason_description,
    requested_ttl,
    created_at,
    expires_at,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
