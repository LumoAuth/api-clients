# ActionRecord


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **string** |  | [optional] [default to undefined]
**seq** | **number** | Position in the organization\&#39;s chain. | [optional] [default to undefined]
**kind** | **string** |  | [optional] [default to undefined]
**event** | **string** |  | [optional] [default to undefined]
**result** | **string** |  | [optional] [default to undefined]
**agentId** | **string** |  | [optional] [default to undefined]
**traceId** | **string** |  | [optional] [default to undefined]
**taskId** | **string** |  | [optional] [default to undefined]
**grantId** | **string** | The just-in-time request or the approval that the record belongs to, as type and id (jit_request:&lt;id&gt; or approval:&lt;id&gt;). The request, its answer, its token, each use and the reported tool calls carry the same value. null for every other record. | [optional] [default to undefined]
**ref** | **string** | The record that this record continues. A record of a just-in-time request or of an approval names the record of the request. A reported tool call names the decision or the use that allowed it. | [optional] [default to undefined]
**recordedAt** | **string** |  | [optional] [default to undefined]
**signed** | **boolean** |  | [optional] [default to undefined]
**kid** | **string** | The key that signed the record. | [optional] [default to undefined]
**record** | **object** | The record exactly as it was signed. | [optional] [default to undefined]
**recordHash** | **string** | sha256: and the SHA-256 of the signed bytes. The next record of the chain names it as prev. | [optional] [default to undefined]
**jws** | **string** | JWS compact serialization of the record. Returned for a single record; null while the signature is on its way. | [optional] [default to undefined]
**outcome** | [**ActionRecordOutcome**](ActionRecordOutcome.md) |  | [optional] [default to undefined]

## Example

```typescript
import { ActionRecord } from '@lumoauth/api-client';

const instance: ActionRecord = {
    id,
    seq,
    kind,
    event,
    result,
    agentId,
    traceId,
    taskId,
    grantId,
    ref,
    recordedAt,
    signed,
    kid,
    record,
    recordHash,
    jws,
    outcome,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
