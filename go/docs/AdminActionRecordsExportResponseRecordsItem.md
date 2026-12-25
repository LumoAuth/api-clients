# AdminActionRecordsExportResponseRecordsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Seq** | Pointer to **int32** |  | [optional] 
**Jws** | Pointer to **string** | The signed record (typ lumo-action-record+jws). | [optional] 
**Payload** | Pointer to **string** | Only for a record that still waits for its signature: the canonical JSON. | [optional] 

## Methods

### NewAdminActionRecordsExportResponseRecordsItem

`func NewAdminActionRecordsExportResponseRecordsItem() *AdminActionRecordsExportResponseRecordsItem`

NewAdminActionRecordsExportResponseRecordsItem instantiates a new AdminActionRecordsExportResponseRecordsItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminActionRecordsExportResponseRecordsItemWithDefaults

`func NewAdminActionRecordsExportResponseRecordsItemWithDefaults() *AdminActionRecordsExportResponseRecordsItem`

NewAdminActionRecordsExportResponseRecordsItemWithDefaults instantiates a new AdminActionRecordsExportResponseRecordsItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetSeq

`func (o *AdminActionRecordsExportResponseRecordsItem) GetSeq() int32`

GetSeq returns the Seq field if non-nil, zero value otherwise.

### GetSeqOk

`func (o *AdminActionRecordsExportResponseRecordsItem) GetSeqOk() (*int32, bool)`

GetSeqOk returns a tuple with the Seq field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSeq

`func (o *AdminActionRecordsExportResponseRecordsItem) SetSeq(v int32)`

SetSeq sets Seq field to given value.

### HasSeq

`func (o *AdminActionRecordsExportResponseRecordsItem) HasSeq() bool`

HasSeq returns a boolean if a field has been set.

### GetJws

`func (o *AdminActionRecordsExportResponseRecordsItem) GetJws() string`

GetJws returns the Jws field if non-nil, zero value otherwise.

### GetJwsOk

`func (o *AdminActionRecordsExportResponseRecordsItem) GetJwsOk() (*string, bool)`

GetJwsOk returns a tuple with the Jws field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetJws

`func (o *AdminActionRecordsExportResponseRecordsItem) SetJws(v string)`

SetJws sets Jws field to given value.

### HasJws

`func (o *AdminActionRecordsExportResponseRecordsItem) HasJws() bool`

HasJws returns a boolean if a field has been set.

### GetPayload

`func (o *AdminActionRecordsExportResponseRecordsItem) GetPayload() string`

GetPayload returns the Payload field if non-nil, zero value otherwise.

### GetPayloadOk

`func (o *AdminActionRecordsExportResponseRecordsItem) GetPayloadOk() (*string, bool)`

GetPayloadOk returns a tuple with the Payload field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPayload

`func (o *AdminActionRecordsExportResponseRecordsItem) SetPayload(v string)`

SetPayload sets Payload field to given value.

### HasPayload

`func (o *AdminActionRecordsExportResponseRecordsItem) HasPayload() bool`

HasPayload returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


