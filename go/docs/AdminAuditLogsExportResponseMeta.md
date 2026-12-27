# AdminAuditLogsExportResponseMeta

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Total** | Pointer to **int32** |  | [optional] 
**Truncated** | Pointer to **bool** | True when older entries match too and are not in the export. | [optional] 
**ExportedAt** | Pointer to **time.Time** |  | [optional] 

## Methods

### NewAdminAuditLogsExportResponseMeta

`func NewAdminAuditLogsExportResponseMeta() *AdminAuditLogsExportResponseMeta`

NewAdminAuditLogsExportResponseMeta instantiates a new AdminAuditLogsExportResponseMeta object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminAuditLogsExportResponseMetaWithDefaults

`func NewAdminAuditLogsExportResponseMetaWithDefaults() *AdminAuditLogsExportResponseMeta`

NewAdminAuditLogsExportResponseMetaWithDefaults instantiates a new AdminAuditLogsExportResponseMeta object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetTotal

`func (o *AdminAuditLogsExportResponseMeta) GetTotal() int32`

GetTotal returns the Total field if non-nil, zero value otherwise.

### GetTotalOk

`func (o *AdminAuditLogsExportResponseMeta) GetTotalOk() (*int32, bool)`

GetTotalOk returns a tuple with the Total field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTotal

`func (o *AdminAuditLogsExportResponseMeta) SetTotal(v int32)`

SetTotal sets Total field to given value.

### HasTotal

`func (o *AdminAuditLogsExportResponseMeta) HasTotal() bool`

HasTotal returns a boolean if a field has been set.

### GetTruncated

`func (o *AdminAuditLogsExportResponseMeta) GetTruncated() bool`

GetTruncated returns the Truncated field if non-nil, zero value otherwise.

### GetTruncatedOk

`func (o *AdminAuditLogsExportResponseMeta) GetTruncatedOk() (*bool, bool)`

GetTruncatedOk returns a tuple with the Truncated field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTruncated

`func (o *AdminAuditLogsExportResponseMeta) SetTruncated(v bool)`

SetTruncated sets Truncated field to given value.

### HasTruncated

`func (o *AdminAuditLogsExportResponseMeta) HasTruncated() bool`

HasTruncated returns a boolean if a field has been set.

### GetExportedAt

`func (o *AdminAuditLogsExportResponseMeta) GetExportedAt() time.Time`

GetExportedAt returns the ExportedAt field if non-nil, zero value otherwise.

### GetExportedAtOk

`func (o *AdminAuditLogsExportResponseMeta) GetExportedAtOk() (*time.Time, bool)`

GetExportedAtOk returns a tuple with the ExportedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetExportedAt

`func (o *AdminAuditLogsExportResponseMeta) SetExportedAt(v time.Time)`

SetExportedAt sets ExportedAt field to given value.

### HasExportedAt

`func (o *AdminAuditLogsExportResponseMeta) HasExportedAt() bool`

HasExportedAt returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


