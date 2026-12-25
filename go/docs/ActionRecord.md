# ActionRecord

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | Pointer to **string** |  | [optional] 
**Seq** | Pointer to **int32** | Position in the organization&#39;s chain. | [optional] 
**Kind** | Pointer to **string** |  | [optional] 
**Event** | Pointer to **string** |  | [optional] 
**Result** | Pointer to **string** |  | [optional] 
**AgentId** | Pointer to **NullableString** |  | [optional] 
**TraceId** | Pointer to **NullableString** |  | [optional] 
**TaskId** | Pointer to **NullableString** |  | [optional] 
**GrantId** | Pointer to **NullableString** | The just-in-time request or the approval that the record belongs to, as type and id (jit_request:&lt;id&gt; or approval:&lt;id&gt;). The request, its answer, its token, each use and the reported tool calls carry the same value. null for every other record. | [optional] 
**Ref** | Pointer to **NullableString** | The record that this record continues. A record of a just-in-time request or of an approval names the record of the request. A reported tool call names the decision or the use that allowed it. | [optional] 
**RecordedAt** | Pointer to **time.Time** |  | [optional] 
**Signed** | Pointer to **bool** |  | [optional] 
**Kid** | Pointer to **NullableString** | The key that signed the record. | [optional] 
**Record** | Pointer to **map[string]interface{}** | The record exactly as it was signed. | [optional] 
**RecordHash** | Pointer to **string** | sha256: and the SHA-256 of the signed bytes. The next record of the chain names it as prev. | [optional] 
**Jws** | Pointer to **NullableString** | JWS compact serialization of the record. Returned for a single record; null while the signature is on its way. | [optional] 
**Outcome** | Pointer to [**NullableActionRecordOutcome**](ActionRecordOutcome.md) |  | [optional] 

## Methods

### NewActionRecord

`func NewActionRecord() *ActionRecord`

NewActionRecord instantiates a new ActionRecord object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewActionRecordWithDefaults

`func NewActionRecordWithDefaults() *ActionRecord`

NewActionRecordWithDefaults instantiates a new ActionRecord object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetId

`func (o *ActionRecord) GetId() string`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *ActionRecord) GetIdOk() (*string, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *ActionRecord) SetId(v string)`

SetId sets Id field to given value.

### HasId

`func (o *ActionRecord) HasId() bool`

HasId returns a boolean if a field has been set.

### GetSeq

`func (o *ActionRecord) GetSeq() int32`

GetSeq returns the Seq field if non-nil, zero value otherwise.

### GetSeqOk

`func (o *ActionRecord) GetSeqOk() (*int32, bool)`

GetSeqOk returns a tuple with the Seq field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSeq

`func (o *ActionRecord) SetSeq(v int32)`

SetSeq sets Seq field to given value.

### HasSeq

`func (o *ActionRecord) HasSeq() bool`

HasSeq returns a boolean if a field has been set.

### GetKind

`func (o *ActionRecord) GetKind() string`

GetKind returns the Kind field if non-nil, zero value otherwise.

### GetKindOk

`func (o *ActionRecord) GetKindOk() (*string, bool)`

GetKindOk returns a tuple with the Kind field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKind

`func (o *ActionRecord) SetKind(v string)`

SetKind sets Kind field to given value.

### HasKind

`func (o *ActionRecord) HasKind() bool`

HasKind returns a boolean if a field has been set.

### GetEvent

`func (o *ActionRecord) GetEvent() string`

GetEvent returns the Event field if non-nil, zero value otherwise.

### GetEventOk

`func (o *ActionRecord) GetEventOk() (*string, bool)`

GetEventOk returns a tuple with the Event field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEvent

`func (o *ActionRecord) SetEvent(v string)`

SetEvent sets Event field to given value.

### HasEvent

`func (o *ActionRecord) HasEvent() bool`

HasEvent returns a boolean if a field has been set.

### GetResult

`func (o *ActionRecord) GetResult() string`

GetResult returns the Result field if non-nil, zero value otherwise.

### GetResultOk

`func (o *ActionRecord) GetResultOk() (*string, bool)`

GetResultOk returns a tuple with the Result field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetResult

`func (o *ActionRecord) SetResult(v string)`

SetResult sets Result field to given value.

### HasResult

`func (o *ActionRecord) HasResult() bool`

HasResult returns a boolean if a field has been set.

### GetAgentId

`func (o *ActionRecord) GetAgentId() string`

GetAgentId returns the AgentId field if non-nil, zero value otherwise.

### GetAgentIdOk

`func (o *ActionRecord) GetAgentIdOk() (*string, bool)`

GetAgentIdOk returns a tuple with the AgentId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAgentId

`func (o *ActionRecord) SetAgentId(v string)`

SetAgentId sets AgentId field to given value.

### HasAgentId

`func (o *ActionRecord) HasAgentId() bool`

HasAgentId returns a boolean if a field has been set.

### SetAgentIdNil

`func (o *ActionRecord) SetAgentIdNil(b bool)`

 SetAgentIdNil sets the value for AgentId to be an explicit nil

### UnsetAgentId
`func (o *ActionRecord) UnsetAgentId()`

UnsetAgentId ensures that no value is present for AgentId, not even an explicit nil
### GetTraceId

`func (o *ActionRecord) GetTraceId() string`

GetTraceId returns the TraceId field if non-nil, zero value otherwise.

### GetTraceIdOk

`func (o *ActionRecord) GetTraceIdOk() (*string, bool)`

GetTraceIdOk returns a tuple with the TraceId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTraceId

`func (o *ActionRecord) SetTraceId(v string)`

SetTraceId sets TraceId field to given value.

### HasTraceId

`func (o *ActionRecord) HasTraceId() bool`

HasTraceId returns a boolean if a field has been set.

### SetTraceIdNil

`func (o *ActionRecord) SetTraceIdNil(b bool)`

 SetTraceIdNil sets the value for TraceId to be an explicit nil

### UnsetTraceId
`func (o *ActionRecord) UnsetTraceId()`

UnsetTraceId ensures that no value is present for TraceId, not even an explicit nil
### GetTaskId

`func (o *ActionRecord) GetTaskId() string`

GetTaskId returns the TaskId field if non-nil, zero value otherwise.

### GetTaskIdOk

`func (o *ActionRecord) GetTaskIdOk() (*string, bool)`

GetTaskIdOk returns a tuple with the TaskId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTaskId

`func (o *ActionRecord) SetTaskId(v string)`

SetTaskId sets TaskId field to given value.

### HasTaskId

`func (o *ActionRecord) HasTaskId() bool`

HasTaskId returns a boolean if a field has been set.

### SetTaskIdNil

`func (o *ActionRecord) SetTaskIdNil(b bool)`

 SetTaskIdNil sets the value for TaskId to be an explicit nil

### UnsetTaskId
`func (o *ActionRecord) UnsetTaskId()`

UnsetTaskId ensures that no value is present for TaskId, not even an explicit nil
### GetGrantId

`func (o *ActionRecord) GetGrantId() string`

GetGrantId returns the GrantId field if non-nil, zero value otherwise.

### GetGrantIdOk

`func (o *ActionRecord) GetGrantIdOk() (*string, bool)`

GetGrantIdOk returns a tuple with the GrantId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetGrantId

`func (o *ActionRecord) SetGrantId(v string)`

SetGrantId sets GrantId field to given value.

### HasGrantId

`func (o *ActionRecord) HasGrantId() bool`

HasGrantId returns a boolean if a field has been set.

### SetGrantIdNil

`func (o *ActionRecord) SetGrantIdNil(b bool)`

 SetGrantIdNil sets the value for GrantId to be an explicit nil

### UnsetGrantId
`func (o *ActionRecord) UnsetGrantId()`

UnsetGrantId ensures that no value is present for GrantId, not even an explicit nil
### GetRef

`func (o *ActionRecord) GetRef() string`

GetRef returns the Ref field if non-nil, zero value otherwise.

### GetRefOk

`func (o *ActionRecord) GetRefOk() (*string, bool)`

GetRefOk returns a tuple with the Ref field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRef

`func (o *ActionRecord) SetRef(v string)`

SetRef sets Ref field to given value.

### HasRef

`func (o *ActionRecord) HasRef() bool`

HasRef returns a boolean if a field has been set.

### SetRefNil

`func (o *ActionRecord) SetRefNil(b bool)`

 SetRefNil sets the value for Ref to be an explicit nil

### UnsetRef
`func (o *ActionRecord) UnsetRef()`

UnsetRef ensures that no value is present for Ref, not even an explicit nil
### GetRecordedAt

`func (o *ActionRecord) GetRecordedAt() time.Time`

GetRecordedAt returns the RecordedAt field if non-nil, zero value otherwise.

### GetRecordedAtOk

`func (o *ActionRecord) GetRecordedAtOk() (*time.Time, bool)`

GetRecordedAtOk returns a tuple with the RecordedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRecordedAt

`func (o *ActionRecord) SetRecordedAt(v time.Time)`

SetRecordedAt sets RecordedAt field to given value.

### HasRecordedAt

`func (o *ActionRecord) HasRecordedAt() bool`

HasRecordedAt returns a boolean if a field has been set.

### GetSigned

`func (o *ActionRecord) GetSigned() bool`

GetSigned returns the Signed field if non-nil, zero value otherwise.

### GetSignedOk

`func (o *ActionRecord) GetSignedOk() (*bool, bool)`

GetSignedOk returns a tuple with the Signed field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSigned

`func (o *ActionRecord) SetSigned(v bool)`

SetSigned sets Signed field to given value.

### HasSigned

`func (o *ActionRecord) HasSigned() bool`

HasSigned returns a boolean if a field has been set.

### GetKid

`func (o *ActionRecord) GetKid() string`

GetKid returns the Kid field if non-nil, zero value otherwise.

### GetKidOk

`func (o *ActionRecord) GetKidOk() (*string, bool)`

GetKidOk returns a tuple with the Kid field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKid

`func (o *ActionRecord) SetKid(v string)`

SetKid sets Kid field to given value.

### HasKid

`func (o *ActionRecord) HasKid() bool`

HasKid returns a boolean if a field has been set.

### SetKidNil

`func (o *ActionRecord) SetKidNil(b bool)`

 SetKidNil sets the value for Kid to be an explicit nil

### UnsetKid
`func (o *ActionRecord) UnsetKid()`

UnsetKid ensures that no value is present for Kid, not even an explicit nil
### GetRecord

`func (o *ActionRecord) GetRecord() map[string]interface{}`

GetRecord returns the Record field if non-nil, zero value otherwise.

### GetRecordOk

`func (o *ActionRecord) GetRecordOk() (*map[string]interface{}, bool)`

GetRecordOk returns a tuple with the Record field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRecord

`func (o *ActionRecord) SetRecord(v map[string]interface{})`

SetRecord sets Record field to given value.

### HasRecord

`func (o *ActionRecord) HasRecord() bool`

HasRecord returns a boolean if a field has been set.

### GetRecordHash

`func (o *ActionRecord) GetRecordHash() string`

GetRecordHash returns the RecordHash field if non-nil, zero value otherwise.

### GetRecordHashOk

`func (o *ActionRecord) GetRecordHashOk() (*string, bool)`

GetRecordHashOk returns a tuple with the RecordHash field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRecordHash

`func (o *ActionRecord) SetRecordHash(v string)`

SetRecordHash sets RecordHash field to given value.

### HasRecordHash

`func (o *ActionRecord) HasRecordHash() bool`

HasRecordHash returns a boolean if a field has been set.

### GetJws

`func (o *ActionRecord) GetJws() string`

GetJws returns the Jws field if non-nil, zero value otherwise.

### GetJwsOk

`func (o *ActionRecord) GetJwsOk() (*string, bool)`

GetJwsOk returns a tuple with the Jws field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetJws

`func (o *ActionRecord) SetJws(v string)`

SetJws sets Jws field to given value.

### HasJws

`func (o *ActionRecord) HasJws() bool`

HasJws returns a boolean if a field has been set.

### SetJwsNil

`func (o *ActionRecord) SetJwsNil(b bool)`

 SetJwsNil sets the value for Jws to be an explicit nil

### UnsetJws
`func (o *ActionRecord) UnsetJws()`

UnsetJws ensures that no value is present for Jws, not even an explicit nil
### GetOutcome

`func (o *ActionRecord) GetOutcome() ActionRecordOutcome`

GetOutcome returns the Outcome field if non-nil, zero value otherwise.

### GetOutcomeOk

`func (o *ActionRecord) GetOutcomeOk() (*ActionRecordOutcome, bool)`

GetOutcomeOk returns a tuple with the Outcome field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOutcome

`func (o *ActionRecord) SetOutcome(v ActionRecordOutcome)`

SetOutcome sets Outcome field to given value.

### HasOutcome

`func (o *ActionRecord) HasOutcome() bool`

HasOutcome returns a boolean if a field has been set.

### SetOutcomeNil

`func (o *ActionRecord) SetOutcomeNil(b bool)`

 SetOutcomeNil sets the value for Outcome to be an explicit nil

### UnsetOutcome
`func (o *ActionRecord) UnsetOutcome()`

UnsetOutcome ensures that no value is present for Outcome, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


