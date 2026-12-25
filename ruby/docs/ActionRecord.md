# LumoAuthApiClient::ActionRecord

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **id** | **String** |  | [optional] |
| **seq** | **Integer** | Position in the organization&#39;s chain. | [optional] |
| **kind** | **String** |  | [optional] |
| **event** | **String** |  | [optional] |
| **result** | **String** |  | [optional] |
| **agent_id** | **String** |  | [optional] |
| **trace_id** | **String** |  | [optional] |
| **task_id** | **String** |  | [optional] |
| **grant_id** | **String** | The just-in-time request or the approval that the record belongs to, as type and id (jit_request:&lt;id&gt; or approval:&lt;id&gt;). The request, its answer, its token, each use and the reported tool calls carry the same value. null for every other record. | [optional] |
| **ref** | **String** | The record that this record continues. A record of a just-in-time request or of an approval names the record of the request. A reported tool call names the decision or the use that allowed it. | [optional] |
| **recorded_at** | **Time** |  | [optional] |
| **signed** | **Boolean** |  | [optional] |
| **kid** | **String** | The key that signed the record. | [optional] |
| **record** | **Object** | The record exactly as it was signed. | [optional] |
| **record_hash** | **String** | sha256: and the SHA-256 of the signed bytes. The next record of the chain names it as prev. | [optional] |
| **jws** | **String** | JWS compact serialization of the record. Returned for a single record; null while the signature is on its way. | [optional] |
| **outcome** | [**ActionRecordOutcome**](ActionRecordOutcome.md) |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::ActionRecord.new(
  id: act_5f2c0e9a7b3d4c1e8f6a2b1c,
  seq: null,
  kind: null,
  event: null,
  result: null,
  agent_id: null,
  trace_id: null,
  task_id: null,
  grant_id: approval:57,
  ref: null,
  recorded_at: null,
  signed: null,
  kid: null,
  record: null,
  record_hash: null,
  jws: null,
  outcome: null
)
```

